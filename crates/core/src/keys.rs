//! What a leaked key or password looks like. The checks of a website, of your
//! code and of Docker images all use this list.

use std::sync::OnceLock;

use regex::{Regex, RegexSet};

use crate::results::Certainty;

/// Keys with a fixed form, so a random text is not a false alarm.
///
/// The first group with a name is the secret itself. Without one, all of it is.
const FIXED: &[(&str, &str)] = &[
    (r"(?-u:\b)(?:AKIA|ASIA)[0-9A-Z]{16}(?-u:\b)", "AWS key"),
    (
        r#"(?i)aws[ -~]{0,20}secret[ -~]{0,20}["'\s:=>]+(?-i:(?P<key>[A-Za-z0-9/+]{40}))(?:[^A-Za-z0-9/+]|$)"#,
        "AWS secret key",
    ),
    (r"(?-u:\b)gh[pousr]_[A-Za-z0-9]{36}", "GitHub key"),
    (r"(?-u:\b)github_pat_[A-Za-z0-9_]{60,}", "GitHub key"),
    (r"(?-u:\b)glpat-[A-Za-z0-9_-]{20,}", "GitLab key"),
    (r"(?-u:\b)[sr]k_live_[A-Za-z0-9]{16,}", "Stripe secret key"),
    (r"(?-u:\b)xox[abeprs]-[A-Za-z0-9-]{10,}", "Slack key"),
    (
        r"https://hooks\.slack\.com/services/T[A-Za-z0-9_/]{20,}",
        "Slack address that accepts messages",
    ),
    (
        r"(?-u:\b)sk-(?:ant|proj)-[A-Za-z0-9_-]{20,}",
        "AI service key",
    ),
    (
        r"(?-u:\b)SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{20,}",
        "SendGrid key",
    ),
    (
        r"(?-u:\b)shp(?:at|ca|pa|ss)_[a-fA-F0-9]{32}(?-u:\b)",
        "Shopify key",
    ),
    (r"(?-u:\b)npm_[A-Za-z0-9]{36}(?-u:\b)", "npm key"),
    (r"(?-u:\b)pypi-AgE[A-Za-z0-9_-]{50,}", "PyPI key"),
    (r"(?-u:\b)rubygems_[a-f0-9]{48}(?-u:\b)", "RubyGems key"),
    (r"(?-u:\b)dckr_pat_[A-Za-z0-9_-]{27}", "Docker key"),
    (
        r"(?-u:\b)do[opr]_v1_[a-f0-9]{64}(?-u:\b)",
        "DigitalOcean key",
    ),
    (r"(?-u:\b)hf_[A-Za-z]{34}(?-u:\b)", "Hugging Face key"),
    (r"(?-u:\b)hv[sb]\.[A-Za-z0-9_-]{24,}", "Vault key"),
    (
        r"(?-u:\b)[0-9]{8,10}:AA[A-Za-z0-9_-]{33}(?-u:\b)",
        "Telegram bot key",
    ),
    (
        r"AccountKey=(?P<key>[A-Za-z0-9+/]{86}==)",
        "Azure storage key",
    ),
    (PRIVATE_KEY, "private key"),
    (
        r#"(?-u:\b)(?:postgres|postgresql|mysql2?|mongodb(?:\+srv)?|rediss?|amqps?)://[^:/@\s"'<>]*:(?P<key>[^@/\s"'<>]+)@[^\s"'<>]+"#,
        "database address with a password",
    ),
    (GOOGLE, "Google key"),
];

/// The long line after the header is the key. A header alone is only a word.
const PRIVATE_KEY: &str = r#"-----BEGIN (?:[A-Z]+ )*PRIVATE KEY(?: BLOCK)?-----(?:(?:\\[nr]|[\s"'+,>|])*(?P<key>[A-Za-z0-9+/=]{20,}))?"#;

/// Some Google keys, such as Firebase, are meant to be public.
const GOOGLE: &str = r"(?-u:\b)AIza[0-9A-Za-z_-]{35}";

/// The words that `NAMED` looks for. Finding them first is many times faster.
const WORDS: &str = "(?i-u)passw|pwd|secret|token|api_?key|access_?key|private_?key|credential";

/// `db_password = "..."` and the like.
const NAMED: &str = r#"(?i)^(?P<name>[a-z0-9_.-]*(?:passw(?:or)?d|pwd|secret|token|api_?key|access_?key|private_?key|credential)[a-z0-9_]*)["']?[ \t]*(?:=>|:=|=|:)[ \t]*(?:"(?P<a>[^"\n]{12,200})"|'(?P<b>[^'\n]{12,200})'|(?P<c>[^\s"'#,;<>(){}$]{16,200})(?:\s|$))"#;

#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    /// What kind of key. This may be shown.
    pub what: &'static str,
    pub certainty: Certainty,
    /// The key itself. Only for comparing. Never show or save it.
    pub value: String,
    /// The line in the text, from 1.
    pub line: usize,
    /// Only the header of a private key, without the key.
    pub only_header: bool,
}

impl Key {
    /// "an AWS key" or "a private key".
    pub fn in_words(&self) -> String {
        in_words(self.what)
    }
}

pub fn in_words(what: &str) -> String {
    let an = what.starts_with(['A', 'a', 'E', 'e', 'I', 'i', 'O', 'o']);
    format!("{} {what}", if an { "an" } else { "a" })
}

/// A longer name than this is no name.
const MOST_NAME: usize = 64;

/// Names with these words hold something else.
const OTHER_NAMES: [&str; 12] = [
    "public", "_id", "url", "name", "path", "file", "csrf", "type", "length", "field", "expir",
    "hash",
];

/// Values with these words are examples, or they read the real value elsewhere.
const NOT_REAL: [&str; 26] = [
    "example",
    "changeme",
    "change_me",
    "change-me",
    "placeholder",
    "your_",
    "your-",
    "yourpassword",
    "xxxx",
    "****",
    "....",
    "dummy",
    "sample",
    "fake",
    "insert",
    "replace",
    "todo",
    "redacted",
    "${",
    "{{",
    "$(",
    "<%",
    "env[",
    "env.",
    "secrets.",
    "123456789",
];

/// Passwords of practice databases on a developer's own computer.
const SIMPLE: [&str; 11] = [
    "password", "pass", "passwd", "secret", "postgres", "root", "admin", "user", "test", "mysql",
    "redis",
];

fn fixed() -> Option<&'static (RegexSet, Vec<Regex>)> {
    static ALL: OnceLock<Option<(RegexSet, Vec<Regex>)>> = OnceLock::new();
    let make = || {
        let set = RegexSet::new(FIXED.iter().map(|(pattern, _)| pattern)).ok()?;
        let each = FIXED.iter().map(|(pattern, _)| Regex::new(pattern).ok());
        Some((set, each.collect::<Option<_>>()?))
    };
    ALL.get_or_init(make).as_ref()
}

fn is_example(value: &str) -> bool {
    let value = value.to_lowercase();
    NOT_REAL.iter().any(|word| value.contains(word))
}

fn line_of(text: &str, position: usize) -> usize {
    text[..position].matches('\n').count() + 1
}

/// All keys with a fixed form.
pub fn fixed_keys(text: &str) -> Vec<Key> {
    let Some((set, each)) = fixed() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for i in set.matches(text) {
        let (pattern, what) = FIXED[i];
        for hit in each[i].captures_iter(text) {
            let Some(all) = hit.get(0) else { continue };
            let key = hit.name("key");
            let value = key.unwrap_or(all).as_str();
            if is_example(value) {
                continue;
            }
            if what.starts_with("database") && is_practice_database(all.as_str(), value) {
                continue;
            }
            found.push(Key {
                what,
                certainty: if pattern == GOOGLE {
                    Certainty::Possible
                } else {
                    Certainty::Proven
                },
                value: value.to_string(),
                line: line_of(text, all.start()),
                only_header: pattern == PRIVATE_KEY && key.is_none(),
            });
        }
    }
    found.sort_by_key(|key| key.line);
    found
}

/// Names that nobody can ever own, for examples: RFC 2606.
fn is_reserved(host: &str) -> bool {
    let name = host
        .split(['/', ':', '?'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    [
        ".example",
        ".test",
        ".invalid",
        "example.com",
        "example.org",
        "example.net",
    ]
    .iter()
    .any(|end| name.ends_with(end))
}

fn is_practice_database(address: &str, password: &str) -> bool {
    let host = address.rsplit('@').next().unwrap_or("");
    SIMPLE.contains(&password.to_lowercase().as_str())
        || password.starts_with(['$', '%', '#', ':', '['])
        || host.starts_with("localhost")
        || is_reserved(host)
        || host.starts_with("127.0.0.1")
}

/// A random-looking value next to a name such as `password`. A person must look.
///
/// `plain` also takes values without quotes, as in `.env` and YAML files.
pub fn named_secrets(text: &str, plain: bool) -> Vec<Key> {
    static ONCE: OnceLock<Option<(Regex, Regex)>> = OnceLock::new();
    let make = || Some((Regex::new(WORDS).ok()?, Regex::new(NAMED).ok()?));
    let Some((words, named)) = ONCE.get_or_init(make) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut done = 0;
    for word in words.find_iter(text) {
        if word.start() < done {
            continue;
        }
        // The name can begin before the word, as in `db_password`.
        let before =
            &text.as_bytes()[done.max(word.start().saturating_sub(MOST_NAME))..word.start()];
        let in_name = |b: &&u8| b.is_ascii_alphanumeric() || b"_.-".contains(b);
        let start = word.start() - before.iter().rev().take_while(in_name).count();
        let end = text.floor_char_boundary(start + MOST_NAME + 300);
        let Some(hit) = named.captures(&text[start..end]) else {
            continue;
        };
        let Some(all) = hit.get(0) else { continue };
        done = start + all.end();
        let value = match (hit.name("a").or(hit.name("b")), hit.name("c")) {
            (Some(quoted), _) => quoted.as_str(),
            (None, Some(bare)) if plain => bare.as_str(),
            _ => continue,
        };
        let name = hit["name"].to_lowercase();
        if OTHER_NAMES.iter().any(|word| name.contains(word)) || !looks_random(value) {
            continue;
        }
        found.push(Key {
            what: "password or key",
            certainty: Certainty::Possible,
            value: value.to_string(),
            line: line_of(text, start),
            only_header: false,
        });
    }
    found
}

/// Letters and numbers mixed, no spaces, and few repeats.
fn looks_random(value: &str) -> bool {
    let has = |fits: fn(&char) -> bool| value.chars().any(|c| fits(&c));
    has(char::is_ascii_digit)
        && has(char::is_ascii_alphabetic)
        && !has(|c| c.is_whitespace() || "(){}[]<>$".contains(*c))
        && !value.contains("://")
        && !value.starts_with(['/', '.', '#', '@'])
        && !is_example(value)
        && surprise(value) >= 3.3
}

/// Shannon entropy: how hard it is to guess the next sign, in bits.
fn surprise(text: &str) -> f64 {
    let mut counts = std::collections::HashMap::new();
    for c in text.chars() {
        *counts.entry(c).or_insert(0u32) += 1;
    }
    let all = f64::from(u32::try_from(text.chars().count()).unwrap_or(u32::MAX));
    let part = |count: &u32| {
        let p = f64::from(*count) / all;
        -p * p.log2()
    };
    counts.values().map(part).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANDOM: &str = "q7Zt0Kx2Wm9Lp4Rv8Nb1Yc6Hs3Jd5Fg7Ta2Qe9U";

    #[test]
    fn keys_are_recognised() {
        // Put together here, so that no scanner takes this file for a leak.
        for (text, word) in [
            (format!("x='{}{}'", "AKIA", "ABCDEFGHIJKLMNOP"), "AWS key"),
            (
                format!("aws_secret_access_key = {}", &format!("{RANDOM}x")[..40]),
                "AWS secret",
            ),
            (format!("{}{}", "sk_live_", "a1".repeat(12)), "Stripe"),
            (format!("{}{}", "ghp_", "a1".repeat(18)), "GitHub"),
            (format!("{}{}", "shpat_", "a1".repeat(16)), "Shopify"),
            (
                format!("-----BEGIN {}-----\n{RANDOM}", "PRIVATE KEY"),
                "private key",
            ),
            (
                format!("postgres://me:{}@db.shop-of-me.com/x", "pw"),
                "database",
            ),
        ] {
            let found = fixed_keys(&text);
            assert_eq!(found.len(), 1, "{word}");
            assert!(found[0].what.contains(word), "{word}");
            assert!(!found[0].only_header);
        }
        let header = fixed_keys(&format!("if text.has('-----BEGIN {}-----')", "PRIVATE KEY"));
        assert!(header[0].only_header);
    }

    #[test]
    fn harmless_text_is_no_key() {
        for fine in [
            // The key from the AWS documentation opens nothing.
            "AKIAIOSFODNN7EXAMPLE",
            "pk_live_aaaaaaaaaaaaaaaaaaaaaaaa", // made to be public
            "const risk_live_data_of_the_company = 1",
            "postgres://localhost/x",
            "postgres://postgres:postgres@db:5432/x",
            "postgres://me:abc123@localhost/x",
            "postgres://me:${DB_PASSWORD}@db.shop-of-me.com/x",
            "postgres://me:abc123@db.example/x",
            "postgres://me:abc123@example.com:5432/x",
            "your API key goes here",
        ] {
            assert!(fixed_keys(fine).is_empty(), "{fine}");
        }
    }

    #[test]
    fn a_random_value_with_a_secret_name_is_a_sign() {
        let quoted = format!("line one\nconst dbPassword = \"{RANDOM}\";");
        let found = named_secrets(&quoted, false);
        assert_eq!((found.len(), found[0].line), (1, 2));
        assert_eq!(found[0].certainty, Certainty::Possible);
        let plain = format!("API_KEY={RANDOM}\n");
        assert_eq!(named_secrets(&plain, true).len(), 1);
        assert!(named_secrets(&plain, false).is_empty());
        for fine in [
            "password = \"correct horse battery staple 1\"",
            "token: \"${{ secrets.NPM_TOKEN_1234 }}\"",
            "secret = ENV[\"MY_SECRET_KEY_2\"]",
            "password_reset_token = \"user_password_reset\"",
            "password: \"aaaaaaaaaaaaaaaa1\"",
            "api_key = \"your_api_key_12345\"",
            "public_key = \"q7Zt0Kx2Wm9Lp4Rv8Nb1Yc6H\"",
        ] {
            assert!(named_secrets(fine, true).is_empty(), "{fine}");
        }
    }
}
