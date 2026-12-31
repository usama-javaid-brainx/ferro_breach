//! Keeping secrets out of the screen, the log and the reports.

use std::fmt;

use crate::exercises::is_secret_name;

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
    #[ignore = "exercise 3: needs is_secret_name"]
    fn exercise_3_normal_values_are_shown() {
        assert_eq!(safe_pair("level", "look"), "level=look");
    }
}
