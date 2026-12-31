//! Your part of milestone 1.
//!
//! Each function works, but in the most careful way possible: until you write
//! it, Ferrobreach refuses, hides or mismatches more than it should. Nothing
//! unsafe can happen while a function is unfinished.
//!
//! Read `docs/learn/m1.md` first. Test one exercise with, for example:
//! `cargo test -- --ignored exercise_1`

use chrono::NaiveDate;

/// Exercise 1. Is the permission over?
///
/// `expires` is the last day that is still allowed. So on that day the answer
/// is `false`, and on the day after it is `true`.
pub fn permission_has_ended(expires: NaiveDate, today: NaiveDate) -> bool {
    // TODO(you): compare the two dates, then delete the next two lines.
    let _ = (expires, today);
    true
}

/// Exercise 2. Write a host name in one standard way.
///
/// People type ` Example.com. ` and mean `example.com`. Remove the spaces
/// around the name, remove one dot at the end, and use small letters.
pub fn tidy_host(host: &str) -> String {
    // TODO(you): build the tidy name, then return it.
    host.to_string()
}

/// Exercise 3. Does this name usually hold a secret?
///
/// The answer is `true` when the name contains one of these words, in small or
/// capital letters: password, secret, token, key, cookie, authorization.
pub fn is_secret_name(name: &str) -> bool {
    // TODO(you): look for the words, then delete the next two lines.
    let _ = name;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    #[test]
    #[ignore = "exercise 1: write permission_has_ended"]
    fn exercise_1_permission_dates() {
        let last_day = day("2027-03-31");
        assert!(!permission_has_ended(last_day, day("2027-01-01")));
        assert!(!permission_has_ended(last_day, day("2027-03-31")));
        assert!(permission_has_ended(last_day, day("2027-04-01")));
    }

    #[test]
    #[ignore = "exercise 2: write tidy_host"]
    fn exercise_2_tidy_host() {
        assert_eq!(tidy_host("example.com"), "example.com");
        assert_eq!(tidy_host("  Example.COM "), "example.com");
        assert_eq!(tidy_host("example.com."), "example.com");
        // Only one dot goes. Two dots is a mistake, and it must stay visible.
        assert_eq!(tidy_host("example.com.."), "example.com.");
    }

    #[test]
    #[ignore = "exercise 3: write is_secret_name"]
    fn exercise_3_secret_names() {
        for name in ["password", "DB_PASSWORD", "Set-Cookie", "x-api-key"] {
            assert!(is_secret_name(name), "{name} should be hidden");
        }
        for name in ["host", "level", "content-type"] {
            assert!(!is_secret_name(name), "{name} is safe to show");
        }
    }
}
