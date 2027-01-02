//! The saved results: one SQLite file on your computer.
//!
//! Each problem gets a number such as FB-012 and keeps it for ever. So you can
//! talk about it, repair it, and check exactly that one again.

use std::path::Path;

use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::private::{make_private_file, make_private_folder};
use crate::results::{Certainty, CheckResult, Outcome};

/// Raise this number and add a step to `prepare` when the tables change.
const TABLES_VERSION: i64 = 1;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("the saved results do not work: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("I can't create the file for the results: {0}")]
    Folder(#[from] std::io::Error),
    #[error("the saved results were made by a newer Ferrobreach (version {0})")]
    TooNew(i64),
    #[error("there is no problem FB-{0:03}. See: ferrobreach view")]
    NoSuchFinding(i64),
}

pub struct Store {
    db: Connection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    /// The same check looked at the same place again and found it fine.
    Fixed,
    /// The check makes no sense there any more, for example because the page
    /// now only sends visitors to another site.
    Gone,
}

impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Status::Open => "Open",
            Status::Fixed => "Fixed",
            Status::Gone => "No longer applies",
        }
    }
}

/// One problem and its history.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub number: i64,
    pub target: String,
    pub check: String,
    pub place: String,
    /// What the tool saw the last time the problem was there.
    pub saw: String,
    pub certainty: Certainty,
    pub first_seen: String,
    pub last_seen: String,
    pub status: Status,
    /// When a check last gave a clear answer about this place.
    pub last_checked: String,
}

impl Finding {
    pub fn name(&self) -> String {
        format!("FB-{:03}", self.number)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SavedScan {
    pub id: i64,
    pub target: String,
    pub time: String,
    pub requests: u32,
}

/// Something that was not a problem: what the last scan says about a check.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub check: String,
    pub place: String,
    pub why: String,
}

/// Everything about the last scan of a target that is not a problem.
#[derive(Debug, Default, PartialEq)]
pub struct Rest {
    pub passed: Vec<Line>,
    pub not_checked: Vec<Line>,
    pub does_not_apply: Vec<Line>,
}

/// Was this a whole scan, or one problem that was checked again?
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Scan,
    Verify,
}

const FINDING: &str = "SELECT id, target, check_id, place, saw, proven, first_seen,
    last_seen, status, last_checked FROM finding";

impl Store {
    /// Open the results, or make a new file. Only your own user can read it.
    pub fn open(folder: &Path) -> Result<Store, StoreError> {
        make_private_folder(folder)?;
        let file = folder.join("results.db");
        make_private_file(&file)?;
        Store::prepare(Connection::open(file)?)
    }

    fn prepare(db: Connection) -> Result<Store, StoreError> {
        // Deleted results are overwritten in the file, not only forgotten.
        db.execute_batch("PRAGMA secure_delete = ON; PRAGMA foreign_keys = ON;")?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > TABLES_VERSION {
            return Err(StoreError::TooNew(version));
        }
        if version == 0 {
            // AUTOINCREMENT never gives an old number to a new problem.
            db.execute_batch(
                "BEGIN;
                 CREATE TABLE scan (
                     id       INTEGER PRIMARY KEY AUTOINCREMENT,
                     target   TEXT NOT NULL,
                     time     TEXT NOT NULL,
                     kind     TEXT NOT NULL,
                     requests INTEGER NOT NULL
                 );
                 CREATE TABLE finding (
                     id           INTEGER PRIMARY KEY AUTOINCREMENT,
                     target       TEXT NOT NULL,
                     check_id     TEXT NOT NULL,
                     place        TEXT NOT NULL,
                     saw          TEXT NOT NULL,
                     proven       INTEGER NOT NULL,
                     first_seen   TEXT NOT NULL,
                     last_seen    TEXT NOT NULL,
                     status       TEXT NOT NULL,
                     last_checked TEXT NOT NULL,
                     UNIQUE (target, check_id, place)
                 );
                 CREATE TABLE line (
                     scan_id  INTEGER NOT NULL REFERENCES scan(id) ON DELETE CASCADE,
                     check_id TEXT NOT NULL,
                     place    TEXT NOT NULL,
                     outcome  TEXT NOT NULL,
                     why      TEXT NOT NULL
                 );
                 PRAGMA user_version = 1;
                 COMMIT;",
            )?;
        }
        Ok(Store { db })
    }

    /// Save a scan. Either everything is saved or nothing.
    pub fn save(
        &mut self,
        target: &str,
        now: Timestamp,
        kind: Kind,
        requests: u32,
        results: &[CheckResult],
    ) -> Result<(), StoreError> {
        let time = now.strftime("%Y-%m-%dT%H:%M:%SZ").to_string();
        let kind = match kind {
            Kind::Scan => "scan",
            Kind::Verify => "verify",
        };
        let all = self.db.transaction()?;
        all.execute(
            "INSERT INTO scan (target, time, kind, requests) VALUES (?1, ?2, ?3, ?4)",
            params![target, time, kind, requests],
        )?;
        let scan = all.last_insert_rowid();
        // Problems come last, so that nothing else about the same place wins.
        let is_problem = |r: &&CheckResult| matches!(r.outcome, Outcome::Problem { .. });
        let fine = results.iter().filter(|r| !is_problem(r));
        for result in fine.chain(results.iter().filter(is_problem)) {
            let (check, place) = (result.check, &result.place);
            let (outcome, why, status) = match &result.outcome {
                Outcome::Problem { saw, certainty } => {
                    let proven = *certainty == Certainty::Proven;
                    all.execute(
                        "INSERT INTO finding (target, check_id, place, saw, proven,
                             first_seen, last_seen, status, last_checked)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, 'open', ?6)
                         ON CONFLICT (target, check_id, place) DO UPDATE SET
                             saw = ?4, proven = ?5, last_seen = ?6,
                             status = 'open', last_checked = ?6",
                        params![target, check, place, saw, proven, time],
                    )?;
                    continue;
                }
                Outcome::Passed => ("passed", "", Some("fixed")),
                Outcome::DoesNotApply(why) => ("does not apply", why.as_str(), Some("gone")),
                Outcome::NotChecked(why) => ("not checked", why.as_str(), None),
            };
            all.execute(
                "INSERT INTO line (scan_id, check_id, place, outcome, why)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![scan, check, place, outcome, why],
            )?;
            // Only an answer about exactly this place closes a problem. "Not
            // checked" never does.
            if let Some(status) = status {
                all.execute(
                    "UPDATE finding SET status = ?4, last_checked = ?5
                     WHERE target = ?1 AND check_id = ?2 AND place = ?3",
                    params![target, check, place, status, time],
                )?;
            }
        }
        all.commit()?;
        Ok(())
    }

    /// All problems of a target, also the repaired ones.
    pub fn findings(&self, target: &str) -> Result<Vec<Finding>, StoreError> {
        let mut question = self
            .db
            .prepare(&format!("{FINDING} WHERE target = ?1 ORDER BY id"))?;
        let rows = question.query_map([target], read_finding)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn finding(&self, number: i64) -> Result<Finding, StoreError> {
        self.db
            .query_row(&format!("{FINDING} WHERE id = ?1"), [number], read_finding)
            .optional()?
            .ok_or(StoreError::NoSuchFinding(number))
    }

    /// The newest whole scan, of one target or of any.
    pub fn last_scan(&self, target: Option<&str>) -> Result<Option<SavedScan>, StoreError> {
        let scan = self
            .db
            .query_row(
                "SELECT id, target, time, requests FROM scan
                 WHERE kind = 'scan' AND (?1 IS NULL OR target = ?1)
                 ORDER BY id DESC LIMIT 1",
                [target],
                |row| {
                    Ok(SavedScan {
                        id: row.get(0)?,
                        target: row.get(1)?,
                        time: row.get(2)?,
                        requests: row.get(3)?,
                    })
                },
            )
            .optional()?;
        Ok(scan)
    }

    /// What a scan says apart from the problems.
    pub fn rest(&self, scan: &SavedScan) -> Result<Rest, StoreError> {
        let mut question = self.db.prepare(
            "SELECT outcome, check_id, place, why FROM line WHERE scan_id = ?1 ORDER BY rowid",
        )?;
        let rows = question.query_map([scan.id], |row| {
            let line = Line {
                check: row.get(1)?,
                place: row.get(2)?,
                why: row.get(3)?,
            };
            Ok((row.get::<_, String>(0)?, line))
        })?;
        let mut rest = Rest::default();
        for row in rows {
            let (outcome, line) = row?;
            match outcome.as_str() {
                "passed" => rest.passed.push(line),
                "does not apply" => rest.does_not_apply.push(line),
                _ => rest.not_checked.push(line),
            }
        }
        Ok(rest)
    }

    /// Delete all results of a target. Gives back how many problems it had.
    pub fn delete(&mut self, target: &str) -> Result<usize, StoreError> {
        let all = self.db.transaction()?;
        all.execute("DELETE FROM scan WHERE target = ?1", [target])?;
        let problems = all.execute("DELETE FROM finding WHERE target = ?1", [target])?;
        all.commit()?;
        Ok(problems)
    }
}

fn read_finding(row: &Row<'_>) -> rusqlite::Result<Finding> {
    let proven: bool = row.get(5)?;
    let status: String = row.get(8)?;
    Ok(Finding {
        number: row.get(0)?,
        target: row.get(1)?,
        check: row.get(2)?,
        place: row.get(3)?,
        saw: row.get(4)?,
        certainty: if proven {
            Certainty::Proven
        } else {
            Certainty::Possible
        },
        first_seen: row.get(6)?,
        last_seen: row.get(7)?,
        status: match status.as_str() {
            "fixed" => Status::Fixed,
            "gone" => Status::Gone,
            // Anything unclear stays open.
            _ => Status::Open,
        },
        last_checked: row.get(9)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store::prepare(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn save(store: &mut Store, day: u32, place: &str, outcome: Outcome) {
        let now = format!("2027-01-{day:02}T00:00:00Z").parse().unwrap();
        let result = CheckResult {
            check: "private-file",
            place: place.to_string(),
            outcome,
        };
        store.save("lab", now, Kind::Scan, 1, &[result]).unwrap();
    }

    fn problem() -> Outcome {
        Outcome::Problem {
            saw: "x".to_string(),
            certainty: Certainty::Proven,
        }
    }

    #[test]
    fn a_problem_keeps_its_number_and_can_come_back() {
        let mut store = store();
        save(&mut store, 1, "a", problem());
        save(&mut store, 2, "b", problem());
        save(&mut store, 3, "a", Outcome::Passed);
        let fixed = store.finding(1).unwrap();
        assert_eq!(
            (fixed.name().as_str(), fixed.status),
            ("FB-001", Status::Fixed)
        );
        assert_eq!(fixed.last_checked, "2027-01-03T00:00:00Z");

        save(&mut store, 4, "a", problem());
        let back = store.finding(1).unwrap();
        assert_eq!(back.status, Status::Open);
        assert_eq!(back.first_seen, "2027-01-01T00:00:00Z");
        assert_eq!(store.findings("lab").unwrap().len(), 2);
    }

    #[test]
    fn silence_and_other_places_never_close_a_problem() {
        let mut store = store();
        save(&mut store, 1, "a", problem());
        save(&mut store, 2, "a", Outcome::NotChecked("no answer".into()));
        save(&mut store, 3, "another place", Outcome::Passed);
        assert_eq!(store.finding(1).unwrap().status, Status::Open);
    }

    #[test]
    fn deleted_numbers_are_never_used_again() {
        let mut store = store();
        save(&mut store, 1, "a", problem());
        assert_eq!(store.delete("lab").unwrap(), 1);
        assert_eq!(store.last_scan(None).unwrap(), None);
        save(&mut store, 2, "a", problem());
        assert!(store.finding(1).is_err());
        assert_eq!(store.findings("lab").unwrap()[0].number, 2);
    }

    #[test]
    fn the_rest_of_a_scan_is_kept() {
        let mut store = store();
        save(&mut store, 1, "a", Outcome::NotChecked("no answer".into()));
        let scan = store.last_scan(Some("lab")).unwrap().unwrap();
        let rest = store.rest(&scan).unwrap();
        assert_eq!(rest.not_checked[0].why, "no answer");
        assert!(rest.passed.is_empty());
        assert_eq!(store.last_scan(Some("other")).unwrap(), None);
    }

    #[cfg(unix)]
    #[test]
    fn only_your_user_can_read_the_results() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        Store::open(folder.path()).unwrap();
        let file = folder.path().join("results.db");
        let mode = file.metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
