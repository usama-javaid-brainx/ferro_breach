//! Secrets and source maps in the JavaScript that every visitor gets.

use ferrobreach_core::results::{Certainty, Results};
use regex::RegexSet;
use scraper::{Html, Selector};
use url::Url;

use crate::visit::{Answer, Ask, Visitor};
use crate::{Site, known_on};

const BOTH: [&str; 2] = ["secret-in-javascript", "source-map"];
const MOST_SCRIPTS: usize = 20;
/// Bundles of React apps are often bigger than a page.
const SCRIPT_SIZE: usize = 8 * 1024 * 1024;

/// Keys with a fixed form, so a random text is not a false alarm.
const KEYS: [(&str, &str, Certainty); 11] = [
    (
        r"\b(AKIA|ASIA)[0-9A-Z]{16}\b",
        "an AWS key",
        Certainty::Proven,
    ),
    (
        r"\bgh[pousr]_[A-Za-z0-9]{36}",
        "a GitHub key",
        Certainty::Proven,
    ),
    (
        r"\bgithub_pat_[A-Za-z0-9_]{60}",
        "a GitHub key",
        Certainty::Proven,
    ),
    (
        r"\b[sr]k_live_[A-Za-z0-9]{16}",
        "a Stripe secret key",
        Certainty::Proven,
    ),
    (
        r"\bxox[abprs]-[A-Za-z0-9-]{10}",
        "a Slack key",
        Certainty::Proven,
    ),
    (
        r"\bsk-(ant|proj)-[A-Za-z0-9_-]{20}",
        "a key for an AI service",
        Certainty::Proven,
    ),
    (
        r"\bSG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{20}",
        "a SendGrid key",
        Certainty::Proven,
    ),
    (
        r"\bglpat-[A-Za-z0-9_-]{20}",
        "a GitLab key",
        Certainty::Proven,
    ),
    (
        r"-----BEGIN ([A-Z]+ )?PRIVATE KEY-----",
        "a private key",
        Certainty::Proven,
    ),
    (
        r"\b(postgres|postgresql|mysql|mongodb(\+srv)?|redis)://[^:/\s]+:[^@/\s]+@",
        "a database address with a password",
        Certainty::Proven,
    ),
    // Some Google keys, such as Firebase, are meant to be public.
    (
        r"\bAIza[0-9A-Za-z_-]{35}",
        "a Google key. Check that it is limited to your site",
        Certainty::Possible,
    ),
];

/// The example key from the AWS documentation opens nothing.
const EXAMPLE: &str = "AKIAIOSFODNN7EXAMPLE";

pub async fn check(visitor: &Visitor<'_>, site: &Site, pages: &[Answer], results: &mut Results) {
    if pages.is_empty() || !results.wants(&BOTH) {
        return;
    }
    let place = site.url.as_str();
    let mut found_key = false;
    let mut found_map = false;
    let mut failed = None;
    // Places with an old problem come first, also when no page links to them now.
    let mut scripts = known_on(site, "secret-in-javascript", results);
    scripts.retain(|known| !pages.iter().any(|p| p.is_html() && p.url == *known));
    let old_scripts = scripts.clone();

    for page in pages.iter().filter(|p| p.is_html()) {
        let (links, inline) = scripts_of(page);
        for link in links {
            // Scripts of other companies are not in your scope file.
            if link.origin() == site.url.origin() && !scripts.contains(&link) {
                scripts.push(link);
            }
        }
        found_key |= report_keys(&inline, page.url.as_str(), results);
    }
    if scripts.len() > MOST_SCRIPTS {
        failed = Some(format!("I read only the first {MOST_SCRIPTS} scripts"));
    }
    let mut maps = known_on(site, "source-map", results);
    for script in scripts.iter().take(MOST_SCRIPTS) {
        let ask = Ask {
            most_bytes: SCRIPT_SIZE,
            ..Ask::PAGE
        };
        let file = match visitor.get(script, &ask).await {
            Ok(file) if file.status.is_success() => file,
            Ok(answer) => {
                if answer.status.is_client_error() {
                    results.now_fine("secret-in-javascript", script.as_str());
                } else if old_scripts.contains(script) {
                    failed = Some(format!("{} gave no clear answer", script.path()));
                }
                continue;
            }
            Err(why) => {
                failed = Some(why.to_string());
                continue;
            }
        };
        if file.body.len() >= SCRIPT_SIZE {
            failed = Some("a script was too big to read completely".to_string());
        }
        let text = file.text();
        found_key |= report_keys(&text, file.url.as_str(), results);
        if results.wants(&["source-map"])
            && let Some(map) = map_address(&file.url, &text)
            && map.origin() == site.url.origin()
            && !maps.contains(&map)
        {
            maps.push(map);
        }
    }
    for map in &maps {
        let place = map.as_str();
        match visitor.get(map, &Ask::PEEK).await {
            Ok(answer) if answer.status.is_server_error() => {
                failed = Some(format!("{} gave an error", map.path()));
            }
            Ok(answer) if answer.status.is_success() && is_source_map(&answer.text()) => {
                found_map = true;
                let saw = "anyone can download this source map";
                results.problem("source-map", place, saw, Certainty::Proven);
            }
            Ok(_) => results.now_fine("source-map", place),
            Err(why) => failed = Some(why.to_string()),
        }
    }
    for (check, found) in BOTH.into_iter().zip([found_key, found_map]) {
        match &failed {
            Some(why) => results.not_checked(check, place, &format!("not completely: {why}")),
            None if !found => results.passed(check, place),
            None => {}
        }
    }
}

/// The addresses of script files, and all the script text inside the page.
fn scripts_of(page: &Answer) -> (Vec<Url>, String) {
    let Ok(all) = Selector::parse("script, link[rel=modulepreload]") else {
        return (Vec::new(), String::new());
    };
    let mut links = Vec::new();
    let mut inline = String::new();
    for script in Html::parse_document(&page.text()).select(&all) {
        let address = script.value().attr("src").or(script.value().attr("href"));
        match address.and_then(|a| page.url.join(a).ok()) {
            Some(link) => links.push(link),
            None => inline.extend(script.text().chain(["\n"])),
        }
    }
    (links, inline)
}

fn report_keys(text: &str, place: &str, results: &mut Results) -> bool {
    let found = keys_in(text);
    if found.is_empty() {
        results.now_fine("secret-in-javascript", place);
        return false;
    }
    // Say what kind of key and where, but never show it.
    let kinds: Vec<&str> = found.iter().map(|(what, _)| *what).collect();
    let saw = format!(
        "it holds {}. I did not test if the key still works",
        kinds.join(" and ")
    );
    let proven = found.iter().any(|(_, c)| *c == Certainty::Proven);
    let certainty = if proven {
        Certainty::Proven
    } else {
        Certainty::Possible
    };
    results.problem("secret-in-javascript", place, &saw, certainty);
    true
}

fn keys_in(text: &str) -> Vec<(&'static str, Certainty)> {
    let text = text.replace(EXAMPLE, "");
    let Ok(all) = RegexSet::new(KEYS.iter().map(|(pattern, ..)| pattern)) else {
        return Vec::new();
    };
    all.matches(&text)
        .into_iter()
        .map(|i| (KEYS[i].1, KEYS[i].2))
        .collect()
}

/// `//# sourceMappingURL=app.js.map` at the end of a script.
fn map_address(script: &Url, text: &str) -> Option<Url> {
    let (_, name) = text.rsplit_once("sourceMappingURL=")?;
    let name = name.split([' ', '\n', '\r', '*']).next()?;
    let map = script.join(name).ok()?;
    matches!(map.scheme(), "http" | "https").then_some(map)
}

/// Only the start of the file was read, so look for words and don't parse it.
fn is_source_map(start: &str) -> bool {
    start.trim_start().starts_with('{') && start.contains("\"version\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_recognised_without_false_alarms() {
        // Put together here, so that no scanner takes this file for a leak.
        for (key, word) in [
            (format!("x='{}{}'", "AKIA", "ABCDEFGHIJKLMNOP"), "AWS"),
            (format!("{}{}", "sk_live_", "a1".repeat(12)), "Stripe"),
            (format!("{}{}", "ghp_", "a1".repeat(18)), "GitHub"),
            (format!("-----BEGIN {}-----", "PRIVATE KEY"), "private key"),
            (format!("postgres://me:{}@db/x", "pw"), "database"),
        ] {
            let found = keys_in(&key);
            assert_eq!(found.len(), 1, "{word}");
            assert!(found[0].0.contains(word), "{word}");
        }
        for fine in [
            EXAMPLE,
            "pk_live_aaaaaaaaaaaaaaaaaaaaaaaa", // made to be public
            "const risk_live_data_of_the_company = 1",
            "postgres://localhost/x",
            "your API key goes here",
        ] {
            assert!(keys_in(fine).is_empty(), "{fine}");
        }
    }

    #[test]
    fn source_maps_are_found_next_to_the_script() {
        let script = Url::parse("http://a.example/js/app.js").unwrap();
        let map = map_address(&script, "x()\n//# sourceMappingURL=app.js.map\n");
        assert_eq!(map.unwrap().path(), "/js/app.js.map");
        let inside = "//# sourceMappingURL=data:application/json;base64,e30=";
        assert_eq!(map_address(&script, inside), None);
        assert!(is_source_map("{\"version\":3,\"sources\":"));
        assert!(!is_source_map("<!doctype html>"));
    }
}
