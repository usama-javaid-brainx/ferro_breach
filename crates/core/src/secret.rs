//! Keeping secrets out of the screen, the log and the reports.

use std::fmt;

pub const HIDDEN: &str = "[hidden]";

/// A value that must never be shown. Printing it gives `[hidden]`.
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Secret(value.into())
    }

    /// The real value. Use it only to log in somewhere, never to print it.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(HIDDEN)
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(HIDDEN)
    }
}

/// A name that contains one of these usually holds a secret.
const SECRET_WORDS: [&str; 9] = [
    "password",
    "passwd",
    "pwd",
    "secret",
    "token",
    "key",
    "cookie",
    "credential",
    "authorization",
];

/// Does this name usually hold a secret?
///
/// It also says yes to `monkey`, because of `key`. That is fine: hiding too
/// much is a small problem, and hiding too little is a leak.
fn is_secret_name(name: &str) -> bool {
    let name = name.to_lowercase();
    SECRET_WORDS.iter().any(|word| name.contains(word))
}

/// What somebody typed as a target, without the places where a web address can
/// hold a secret: `user:password@` and everything after `?` or `#`.
pub fn safe_target(asked: &str) -> String {
    let (place, rest) = match asked.find(['?', '#']) {
        Some(end) => (&asked[..end], HIDDEN),
        None => (asked, ""),
    };
    match place.rfind('@') {
        Some(at) => format!("{HIDDEN}{}{rest}", &place[at..]),
        None => format!("{place}{rest}"),
    }
}

/// `name=value`, with the value hidden when the name sounds secret.
pub fn safe_pair(name: &str, value: &str) -> String {
    if is_secret_name(name) {
        format!("{name}={HIDDEN}")
    } else {
        format!("{name}={value}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_never_prints() {
        let secret = Secret::new("hunter2");
        assert_eq!(format!("{secret} {secret:?}"), "[hidden] [hidden]");
        assert_eq!(secret.reveal(), "hunter2");
    }

    #[test]
    fn secret_values_are_hidden() {
        assert_eq!(safe_pair("password", "hunter2"), "password=[hidden]");
    }

    #[test]
    fn normal_values_are_shown() {
        assert_eq!(safe_pair("level", "look"), "level=look");
    }

    #[test]
    fn secret_names_are_recognised() {
        for name in ["password", "DB_PASSWORD", "Set-Cookie", "x-api-key"] {
            assert!(is_secret_name(name), "{name} should be hidden");
        }
        for name in ["host", "level", "content-type"] {
            assert!(!is_secret_name(name), "{name} is safe to show");
        }
    }

    #[test]
    fn a_web_address_loses_its_secrets() {
        assert_eq!(
            safe_target("https://me:hunter2@a.example/x?token=abc"),
            "[hidden]@a.example/x[hidden]"
        );
        assert_eq!(safe_target("a.example/#abc"), "a.example/[hidden]");
        assert_eq!(safe_target("my-lab"), "my-lab");
    }
}
