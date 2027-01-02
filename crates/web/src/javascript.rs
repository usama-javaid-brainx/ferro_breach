//! Secrets and source maps in the JavaScript that every visitor gets.

use ferrobreach_core::keys::fixed_keys;
use ferrobreach_core::results::{Certainty, Results};
use scraper::{Html, Selector};
use url::Url;

use crate::visit::{Answer, Ask, Visitor};
use crate::{Site, known_on};

const BOTH: [&str; 2] = ["secret-in-javascript", "source-map"];
const MOST_SCRIPTS: usize = 20;
/// Bundles of React apps are often bigger than a page.
const SCRIPT_SIZE: usize = 8 * 1024 * 1024;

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
    let found = fixed_keys(text);
    if found.is_empty() {
        results.now_fine("secret-in-javascript", place);
        return false;
    }
    // Say what kind of key and where, but never show it.
    let mut kinds: Vec<&str> = found.iter().map(|key| key.what).collect();
    kinds.sort_unstable();
    kinds.dedup();
    let saw = format!(
        "it holds: {}. I did not test if it still works",
        kinds.join(", ")
    );
    let proven = found.iter().any(|key| key.certainty == Certainty::Proven);
    let certainty = if proven {
        Certainty::Proven
    } else {
        Certainty::Possible
    };
    results.problem("secret-in-javascript", place, &saw, certainty);
    true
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
