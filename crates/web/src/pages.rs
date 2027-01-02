//! Visits the pages of a site and looks at headers, cookies and CORS.

use ferrobreach_core::results::{Certainty, Results};
use ferrobreach_core::scope::AllowedHost;
use scraper::{Html, Selector};
use url::Url;

use crate::visit::{Answer, Ask, NoAnswer, Visitor};
use crate::{Site, known_on};

/// The home page and a few more. App M6 brings the real page finder.
const MOST_PAGES: usize = 10;
/// An invented website. The ending `.invalid` can never exist.
const STRANGER: &str = "https://stranger.invalid";

const HEADERS: [&str; 6] = [
    "hsts-missing",
    "csp-missing",
    "csp-weak",
    "framing",
    "content-type-guess",
    "version-shown",
];
const COOKIES: [&str; 3] = ["cookie-secure", "cookie-httponly", "cookie-samesite"];
const JAVASCRIPT: [&str; 2] = ["secret-in-javascript", "source-map"];

/// Links with these words may change something, so they are never opened.
const DANGEROUS_WORDS: [&str; 16] = [
    "logout",
    "log-out",
    "signout",
    "sign-out",
    "delete",
    "remove",
    "destroy",
    "unsubscribe",
    "cancel",
    "confirm",
    "approve",
    "accept",
    "reset",
    "buy",
    "pay",
    "add",
];

pub async fn check(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    site: &Site,
    results: &mut Results,
) -> Vec<Answer> {
    let needs_pages = results.wants(&HEADERS)
        || results.wants(&COOKIES)
        || results.wants(&JAVASCRIPT)
        || results.wants(&["cors-open"]);
    if !needs_pages {
        return Vec::new();
    }
    let place = site.url.as_str();
    let all = || {
        HEADERS
            .iter()
            .chain(&COOKIES)
            .chain(&JAVASCRIPT)
            .chain(&["cors-open"])
    };
    let home = match visitor.get(&site.url, &Ask::PAGE).await {
        Ok(home) => home,
        Err(why) => {
            for check in all() {
                results.not_checked(check, place, &why.to_string());
            }
            return Vec::new();
        }
    };
    if let Some(other) = elsewhere(site, &home) {
        // For example http://site, which only sends visitors to https://site.
        for check in all() {
            let why = format!("it only sends visitors to {other}");
            results.does_not_apply(check, place, &why);
        }
        return Vec::new();
    }
    if home.status.is_server_error() {
        for check in all() {
            let why = format!("the home page gives error {}", home.status.as_u16());
            results.not_checked(check, place, &why);
        }
        return Vec::new();
    }
    check_headers(visitor, host, site, &home, results);

    let mut pages = vec![home];
    for link in links(site, &pages[0]) {
        if pages.len() >= MOST_PAGES {
            break;
        }
        if let Ok(page) = visitor.get(&link, &Ask::PAGE).await
            && elsewhere(site, &page).is_none()
        {
            pages.push(page);
        }
    }
    check_cookies(site, &pages, results);
    check_cors(visitor, site, &pages, results).await;
    pages
}

/// Did this page send us to another site?
fn elsewhere(site: &Site, page: &Answer) -> Option<String> {
    let end = page.points_to.as_ref().unwrap_or(&page.url);
    (end.origin() != site.url.origin()).then(|| end.origin().ascii_serialization())
}

/// Links to the same site that are safe to open.
fn links(site: &Site, page: &Answer) -> Vec<Url> {
    let mut found: Vec<Url> = Vec::new();
    if !page.is_html() {
        return found;
    }
    let Ok(anchors) = Selector::parse("a[href]") else {
        return found;
    };
    for anchor in Html::parse_document(&page.text()).select(&anchors) {
        let link = anchor.value().attr("href").unwrap_or_default();
        let Ok(mut link) = page.url.join(link) else {
            continue;
        };
        link.set_fragment(None);
        if is_safe_link(&link)
            && link.origin() == site.url.origin()
            && link != page.url
            && !found.contains(&link)
        {
            found.push(link);
        }
    }
    found
}

/// Some sites delete or buy things with a simple link. Better to miss a page.
fn is_safe_link(link: &Url) -> bool {
    let path = link.path().to_lowercase();
    let words: Vec<&str> = path.split(|c: char| !c.is_alphanumeric()).collect();
    link.query().is_none()
        && !DANGEROUS_WORDS
            .iter()
            .any(|bad| words.contains(bad) || (bad.len() > 5 && path.contains(bad)))
}

fn check_headers(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    site: &Site,
    home: &Answer,
    results: &mut Results,
) {
    let place = site.url.as_str();
    let is_ip = host.name().parse::<std::net::IpAddr>().is_ok();
    if !site.is_https() {
        results.does_not_apply("hsts-missing", place, "browsers ignore it without HTTPS");
    } else if is_ip || visitor.is_this_computer(host) {
        results.does_not_apply("hsts-missing", place, "it works only for real site names");
    } else {
        let bad = hsts_problem(home.header("strict-transport-security").as_deref());
        results.judge("hsts-missing", place, bad);
    }

    let nosniff = home
        .header("x-content-type-options")
        .is_some_and(|v| v.to_lowercase().contains("nosniff"));
    let bad = (!nosniff).then(|| "X-Content-Type-Options: nosniff is missing".to_string());
    results.judge("content-type-guess", place, bad);

    let shown: Vec<String> = ["server", "x-powered-by", "x-aspnet-version"]
        .into_iter()
        .filter_map(|name| Some((name, home.header(name)?)))
        .filter(|(_, value)| value.chars().any(|c| c.is_ascii_digit()))
        .map(|(name, value)| format!("{name}: {}", short(&value)))
        .collect();
    let bad = (!shown.is_empty()).then(|| shown.join(", "));
    results.judge("version-shown", place, bad);

    if !home.is_html() {
        for check in ["csp-missing", "csp-weak", "framing"] {
            results.does_not_apply(check, place, "the home page is not a web page");
        }
        return;
    }
    let from_header = home.header("content-security-policy");
    let in_page = policy_in_page(&home.text());
    let framing = from_header
        .as_deref()
        .is_some_and(|p| directive(p, "frame-ancestors").is_some_and(|v| !v.contains(&"*")))
        || home.header("x-frame-options").is_some_and(|v| {
            let v = v.to_lowercase();
            v.contains("deny") || v.contains("sameorigin")
        });
    let bad = (!framing).then(|| "no frame-ancestors and no X-Frame-Options".to_string());
    results.judge("framing", place, bad);

    match from_header.or(in_page) {
        Some(policy) => {
            results.passed("csp-missing", place);
            results.judge("csp-weak", place, policy_problem(&policy));
        }
        None => {
            let saw = "the home page has no policy".to_string();
            results.judge("csp-missing", place, Some(saw));
            results.does_not_apply("csp-weak", place, "there is no policy yet");
        }
    }
}

/// `max-age=0` switches the protection off, so it counts as missing.
fn hsts_problem(value: Option<&str>) -> Option<String> {
    let Some(value) = value else {
        return Some("Strict-Transport-Security is missing".to_string());
    };
    let seconds = value
        .to_lowercase()
        .split(';')
        .filter_map(|part| part.trim().strip_prefix("max-age=").map(str::to_string))
        .find_map(|n| n.trim_matches('"').parse::<u64>().ok());
    match seconds {
        Some(1..) => None,
        _ => Some("Strict-Transport-Security has no valid time".to_string()),
    }
}

fn policy_in_page(html: &str) -> Option<String> {
    let metas = Selector::parse("meta[http-equiv][content]").ok()?;
    Html::parse_document(html)
        .select(&metas)
        .filter(|m| {
            m.value()
                .attr("http-equiv")
                .is_some_and(|v| v.eq_ignore_ascii_case("content-security-policy"))
        })
        .find_map(|m| m.value().attr("content").map(str::to_string))
}

/// The values of one rule in a policy, such as `script-src`.
fn directive<'p>(policy: &'p str, name: &str) -> Option<Vec<&'p str>> {
    policy.split([';', ',']).find_map(|rule| {
        let mut words = rule.split_whitespace();
        words
            .next()
            .filter(|first| first.eq_ignore_ascii_case(name))
            .map(|_| words.collect())
    })
}

fn policy_problem(policy: &str) -> Option<String> {
    let Some(scripts) =
        directive(policy, "script-src").or_else(|| directive(policy, "default-src"))
    else {
        return Some("it has no rule for scripts".to_string());
    };
    // With a nonce or a hash, browsers ignore 'unsafe-inline'. And with
    // 'strict-dynamic' they ignore the list of addresses.
    let has = |start: &str| scripts.iter().any(|v| v.to_lowercase().starts_with(start));
    let safe_inline = has("'nonce-") || has("'sha");
    if has("'unsafe-inline'") && !safe_inline {
        return Some("scripts may use 'unsafe-inline'".to_string());
    }
    let wide = ["*", "http:", "https:"]
        .into_iter()
        .find(|w| scripts.iter().any(|v| v.eq_ignore_ascii_case(w)));
    match wide {
        Some(wide) if !has("'strict-dynamic'") => Some(format!("scripts may come from {wide}")),
        _ => None,
    }
}

#[derive(Debug, PartialEq)]
struct Cookie {
    name: String,
    secure: bool,
    http_only: bool,
    same_site: bool,
}

/// Read one `Set-Cookie` line. The value is never kept.
fn read_cookie(line: &str) -> Option<Cookie> {
    let mut parts = line.split(';').map(str::trim);
    let (name, value) = parts.next()?.split_once('=')?;
    let rules: Vec<String> = parts.map(str::to_lowercase).collect();
    let deletes = value.is_empty() || rules.iter().any(|r| r == "max-age=0");
    (!deletes && !name.is_empty()).then(|| Cookie {
        name: name.trim().to_string(),
        secure: rules.iter().any(|r| r == "secure"),
        http_only: rules.iter().any(|r| r == "httponly"),
        same_site: rules
            .iter()
            .any(|r| r == "samesite=lax" || r == "samesite=strict"),
    })
}

/// Login cookies have names such as `session`, `connect.sid` or `auth_token`.
fn is_login_cookie(name: &str) -> bool {
    let name = name.to_lowercase();
    // These protect against CSRF, and JavaScript must be able to read them.
    let is_csrf = name.contains("csrf") || name.contains("xsrf");
    !is_csrf
        && ["sess", "sid", "auth", "token", "jwt", "login", "remember"]
            .iter()
            .any(|word| name.contains(word))
}

fn check_cookies(site: &Site, pages: &[Answer], results: &mut Results) {
    let cookies: Vec<Cookie> = pages
        .iter()
        .flat_map(|page| &page.cookies)
        .filter_map(|line| read_cookie(line))
        .filter(|cookie| is_login_cookie(&cookie.name))
        .collect();
    let place = site.url.as_str();
    if cookies.is_empty() {
        for check in COOKIES {
            let why = "I saw no login cookie without logging in. That comes in App M6";
            results.not_checked(check, place, why);
        }
        return;
    }
    let bad = |is_fine: fn(&Cookie) -> bool, missing: &str| {
        let mut names: Vec<&str> = cookies
            .iter()
            .filter(|c| !is_fine(c))
            .map(|c| c.name.as_str())
            .collect();
        names.sort();
        names.dedup();
        (!names.is_empty()).then(|| format!("{} has no {missing}", short(&names.join(", "))))
    };
    results.judge("cookie-secure", place, bad(|c| c.secure, "Secure"));
    results.judge("cookie-httponly", place, bad(|c| c.http_only, "HttpOnly"));
    let saw = bad(|c| c.same_site, "SameSite=Lax or Strict");
    results.judge("cookie-samesite", place, saw);
}

/// Ask for a page as if another website wanted to read it.
async fn check_cors(visitor: &Visitor<'_>, site: &Site, pages: &[Answer], results: &mut Results) {
    if !results.wants(&["cors-open"]) {
        return;
    }
    let known = known_on(site, "cors-open", results);
    let others: Vec<&Url> = pages.iter().take(4).map(|p| &p.url).collect();
    let others = others.into_iter().filter(|url| !known.contains(url));
    let (mut asked, mut found) = (false, false);
    for (url, was_bad) in known
        .iter()
        .map(|u| (u, true))
        .chain(others.map(|u| (u, false)))
    {
        // One example is enough, because the rule is often the same everywhere.
        if found && !was_bad {
            break;
        }
        match allows_strangers(visitor, url).await {
            Ok(Some(saw)) => {
                found = true;
                results.problem("cors-open", url.as_str(), &saw, Certainty::Proven);
            }
            Ok(None) => {
                asked = true;
                results.now_fine("cors-open", url.as_str());
            }
            Err(why) if was_bad => {
                results.not_checked("cors-open", url.as_str(), &why.to_string());
            }
            Err(_) => {}
        }
    }
    let place = site.url.as_str();
    if asked && !found {
        results.passed("cors-open", place);
    } else if !found {
        results.not_checked("cors-open", place, "no page answered");
    }
}

async fn allows_strangers(visitor: &Visitor<'_>, url: &Url) -> Result<Option<String>, NoAnswer> {
    for origin in [STRANGER, "null"] {
        let ask = Ask {
            origin: Some(origin),
            ..Ask::PEEK
        };
        let answer = visitor.get(url, &ask).await?;
        if answer.status.is_server_error() {
            let why = format!("the server gave error {}", answer.status.as_u16());
            return Err(NoAnswer::Failed(why));
        }
        let allowed = answer.header("access-control-allow-origin");
        let with_login = answer
            .header("access-control-allow-credentials")
            .is_some_and(|v| v.eq_ignore_ascii_case("true"));
        if with_login && allowed.as_deref() == Some(origin) {
            return Ok(Some(format!("it allowed {origin}, with cookies")));
        }
    }
    Ok(None)
}

/// A hostile server could send a very long text.
fn short(text: &str) -> String {
    text.chars().take(80).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_that_change_things_are_not_opened() {
        let safe =
            |path: &str| is_safe_link(&Url::parse(&format!("http://a.example{path}")).unwrap());
        for path in [
            "/logout",
            "/users/1/delete",
            "/cart/add",
            "/x?action=delete",
            "/account/deleteMe",
            "/newsletter/unsubscribe/abc",
        ] {
            assert!(!safe(path), "{path} should not be opened");
        }
        for path in ["/login", "/about", "/address", "/paypal-info"] {
            assert!(safe(path), "{path} is fine");
        }
    }

    #[test]
    fn cookies_are_judged_by_their_rules() {
        let weak = read_cookie("session=abc").unwrap();
        assert!(!weak.secure && !weak.http_only && !weak.same_site);
        let good = read_cookie("sid=a; Path=/; SECURE; HttpOnly; SameSite=Lax").unwrap();
        assert!(good.secure && good.http_only && good.same_site);
        // SameSite=None is the open door, written on purpose.
        assert!(!read_cookie("sid=a; SameSite=None").unwrap().same_site);
        // A server that deletes a cookie does not need rules.
        assert_eq!(read_cookie("session=; Max-Age=0"), None);

        assert!(is_login_cookie("connect.sid") && is_login_cookie("laravel_session"));
        assert!(!is_login_cookie("XSRF-TOKEN") && !is_login_cookie("theme"));
    }

    #[test]
    fn policies_are_judged_like_a_browser_does() {
        for weak in [
            "default-src *",
            "script-src 'self' 'unsafe-inline'",
            "script-src https:",
            "img-src 'self'",
        ] {
            assert!(policy_problem(weak).is_some(), "{weak}");
        }
        for good in [
            "default-src 'self'",
            "default-src *; script-src 'self'",
            "script-src 'nonce-abc' 'unsafe-inline'",
            "script-src 'nonce-abc' 'strict-dynamic' https:",
        ] {
            assert_eq!(policy_problem(good), None, "{good}");
        }
    }

    #[test]
    fn hsts_needs_a_real_time() {
        assert!(hsts_problem(None).is_some());
        assert!(hsts_problem(Some("max-age=0")).is_some());
        assert!(hsts_problem(Some("includeSubDomains")).is_some());
        assert_eq!(hsts_problem(Some("max-age=31536000; preload")), None);
    }
}
