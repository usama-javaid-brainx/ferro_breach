//! What the checks found, and honestly also what they could not check.

use std::collections::HashSet;

use crate::secret::safe_target;

/// The reason when a person did not choose a check.
pub const LEFT_OUT: &str = "you left it out";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Certainty {
    /// The tool saw it itself.
    Proven,
    /// There are signs, but a person must look.
    Possible,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Problem {
        saw: String,
        certainty: Certainty,
    },
    Passed,
    /// The check failed, was refused or was skipped. This is never "passed".
    NotChecked(String),
    /// The check makes no sense here, such as email records for an IP address.
    DoesNotApply(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckResult {
    pub check: &'static str,
    pub place: String,
    pub outcome: Outcome,
}

/// Collects results, but only for the checks that were chosen.
#[derive(Debug)]
pub struct Results {
    chosen: HashSet<&'static str>,
    list: Vec<CheckResult>,
    /// Places with a problem in an earlier scan: check and place.
    known: Vec<(&'static str, String)>,
    /// How to write a place without secrets.
    tidy: fn(&str) -> String,
}

impl Results {
    pub fn new(chosen: &[&'static str]) -> Results {
        Results {
            chosen: chosen.iter().copied().collect(),
            list: Vec::new(),
            known: Vec::new(),
            tidy: safe_target,
        }
    }

    /// For files. A path such as `@types/x` is no web address with a password.
    pub fn of_files(chosen: &[&'static str]) -> Results {
        Results {
            tidy: str::to_string,
            ..Results::new(chosen)
        }
    }

    /// Files are read completely, so an old problem that no check found again
    /// is gone. But not if something near it could not be checked.
    /// `inside` says if a place belongs to this scan at all.
    pub fn close_the_rest(&mut self, inside: impl Fn(&str) -> bool) {
        for (check, place) in self.known.clone() {
            let unclear = self.list.iter().any(|r| {
                r.check == check
                    && match &r.outcome {
                        Outcome::NotChecked(_) => place.starts_with(&r.place),
                        _ => r.place == place,
                    }
            });
            let problem = |r: &&CheckResult| matches!(r.outcome, Outcome::Problem { .. });
            let moved = self.list.iter().filter(problem).any(|r| r.place == place);
            if !inside(&place) || unclear {
                continue;
            }
            if moved {
                // For example, a weakness that attackers began to use.
                self.does_not_apply(check, &place, "it is now listed as another problem");
            } else {
                self.passed(check, &place);
            }
        }
    }

    /// Earlier problems. Each check looks at these places again, because only
    /// a fresh look can tell that a problem is gone. Silence proves nothing.
    pub fn with_known(mut self, known: Vec<(&'static str, String)>) -> Results {
        self.known = known;
        self
    }

    pub fn known(&self, check: &str) -> Vec<String> {
        let of_check = self.known.iter().filter(|(c, _)| *c == check);
        of_check.map(|(_, place)| place.clone()).collect()
    }

    /// The check looked at exactly this place and it was fine. Kept only when
    /// the place had a problem before, so that the list stays short.
    pub fn now_fine(&mut self, check: &'static str, place: &str) {
        let place = (self.tidy)(place);
        if self.known.iter().any(|(c, p)| *c == check && *p == place) {
            self.passed(check, &place);
        }
    }

    /// Is at least one of these checks wanted? If not, no request is needed.
    pub fn wants(&self, checks: &[&str]) -> bool {
        checks.iter().any(|c| self.chosen.contains(c))
    }

    pub fn problem(&mut self, check: &'static str, place: &str, saw: &str, certainty: Certainty) {
        let saw = saw.to_string();
        self.add(check, place, Outcome::Problem { saw, certainty });
    }

    pub fn passed(&mut self, check: &'static str, place: &str) {
        self.add(check, place, Outcome::Passed);
    }

    pub fn not_checked(&mut self, check: &'static str, place: &str, why: &str) {
        self.add(check, place, Outcome::NotChecked(why.to_string()));
    }

    pub fn does_not_apply(&mut self, check: &'static str, place: &str, why: &str) {
        self.add(check, place, Outcome::DoesNotApply(why.to_string()));
    }

    /// "Passed", unless this check already said something about this place or
    /// about a part of it.
    pub fn passed_if_quiet(&mut self, check: &'static str, place: &str) {
        let has_result = |r: &CheckResult| r.check == check && r.place.starts_with(place);
        if !self.list.iter().any(has_result) {
            self.passed(check, place);
        }
    }

    /// Say "does not apply" only if this check has no result for this place yet.
    pub fn does_not_apply_if_quiet(&mut self, check: &'static str, place: &str, why: &str) {
        let has_result = |r: &CheckResult| r.check == check && r.place.starts_with(place);
        if !self.list.iter().any(has_result) {
            self.does_not_apply(check, place, why);
        }
    }

    /// A problem when `bad` holds the reason, and passed when it is empty.
    pub fn judge(&mut self, check: &'static str, place: &str, bad: Option<String>) {
        match bad {
            Some(saw) => self.problem(check, place, &saw, Certainty::Proven),
            None => self.passed(check, place),
        }
    }

    fn add(&mut self, check: &'static str, place: &str, outcome: Outcome) {
        // A link on a page can hold a token, so it is cleaned here, once for all.
        let result = CheckResult {
            check,
            place: (self.tidy)(place),
            outcome,
        };
        if self.chosen.contains(check) && !self.list.contains(&result) {
            self.list.push(result);
        }
    }

    /// Every check must leave a trace. One without any result is "not checked".
    pub fn finish(
        mut self,
        all: impl Iterator<Item = &'static str>,
        place: &str,
    ) -> Vec<CheckResult> {
        for check in all {
            if self.list.iter().any(|r| r.check == check) {
                continue;
            }
            let why = if self.chosen.contains(check) {
                "there was nothing to look at"
            } else {
                LEFT_OUT
            };
            self.list.push(CheckResult {
                check,
                place: place.to_string(),
                outcome: Outcome::NotChecked(why.to_string()),
            });
        }
        self.list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skipped_check_is_never_passed() {
        let mut results = Results::new(&["a", "c"]);
        results.passed("a", "x");
        results.passed("b", "x"); // not chosen, so it is not kept
        let list = results.finish(["a", "b", "c"].into_iter(), "my-lab");
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].outcome, Outcome::Passed);
        assert_eq!(
            list[1].outcome,
            Outcome::NotChecked("you left it out".into())
        );
        assert!(matches!(list[2].outcome, Outcome::NotChecked(_)));
    }

    #[test]
    fn old_problems_close_only_after_a_clear_look() {
        let known = ["app/a", "app/b", "app/c", "other/d"];
        let known = known.map(|place| ("x", place.to_string())).to_vec();
        let mut results = Results::of_files(&["x"]).with_known(known);
        results.problem("x", "app/a", "still here", Certainty::Proven);
        results.not_checked("x", "app/b", "too big");
        results.close_the_rest(|place| place.starts_with("app/"));
        let list = results.finish(["x"].into_iter(), "");
        let passed: Vec<_> = list
            .iter()
            .filter(|r| r.outcome == Outcome::Passed)
            .collect();
        assert_eq!(passed.len(), 1);
        assert_eq!(passed[0].place, "app/c");
    }

    #[test]
    fn a_token_in_an_address_is_not_kept() {
        let mut results = Results::new(&["a"]);
        results.passed("a", "https://a.example/x?token=abc");
        let list = results.finish(["a"].into_iter(), "");
        assert!(!list[0].place.contains("abc"));
    }
}
