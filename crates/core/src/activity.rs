//! The activity log: what the tool did, when, and to what.
//!
//! It lives in one SQLite file on your computer. If somebody asks "was that
//! you?", this is your answer.

use std::path::Path;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{Connection, params};

use crate::secret::safe_pair;

/// Raise this number and add a step to `prepare` when the tables change.
const TABLES_VERSION: i64 = 1;

#[derive(Debug, thiserror::Error)]
pub enum LogError {
    #[error("the activity log does not work: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("I can't create the folder for the activity log: {0}")]
    Folder(#[from] std::io::Error),
    #[error("the activity log was made by a newer Ferrobreach (version {0})")]
    TooNew(i64),
}

pub struct ActivityLog {
    db: Connection,
}

#[derive(Debug, PartialEq)]
pub struct Entry {
    pub time: String,
    pub action: String,
    pub target: String,
    pub result: String,
    pub details: String,
}

impl ActivityLog {
    /// Open the log file, or make it. Only your own user can read it.
    pub fn open(folder: &Path) -> Result<Self, LogError> {
        make_private_folder(folder)?;
        ActivityLog::prepare(Connection::open(folder.join("activity.db"))?)
    }

    fn prepare(db: Connection) -> Result<Self, LogError> {
        let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > TABLES_VERSION {
            return Err(LogError::TooNew(version));
        }
        if version == 0 {
            db.execute_batch(
                "BEGIN;
                 CREATE TABLE activity (
                     id      INTEGER PRIMARY KEY,
                     time    TEXT NOT NULL,
                     action  TEXT NOT NULL,
                     target  TEXT NOT NULL,
                     result  TEXT NOT NULL,
                     details TEXT NOT NULL
                 );
                 PRAGMA user_version = 1;
                 COMMIT;",
            )?;
        }
        Ok(ActivityLog { db })
    }

    /// Write one line. Details with a secret name are hidden before saving.
    pub fn record(
        &self,
        now: DateTime<Utc>,
        action: &str,
        target: &str,
        result: &str,
        details: &[(&str, &str)],
    ) -> Result<(), LogError> {
        let details: Vec<String> = details.iter().map(|(n, v)| safe_pair(n, v)).collect();
        self.db.execute(
            "INSERT INTO activity (time, action, target, result, details)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                now.to_rfc3339_opts(SecondsFormat::Secs, true),
                action,
                target,
                result,
                details.join(" ")
            ],
        )?;
        Ok(())
    }

    /// The newest lines, newest first.
    pub fn latest(&self, how_many: u32) -> Result<Vec<Entry>, LogError> {
        let mut question = self.db.prepare(
            "SELECT time, action, target, result, details
             FROM activity ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = question.query_map([how_many], |row| {
            Ok(Entry {
                time: row.get(0)?,
                action: row.get(1)?,
                target: row.get(2)?,
                result: row.get(3)?,
                details: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

#[cfg(unix)]
fn make_private_folder(folder: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
}

#[cfg(not(unix))]
fn make_private_folder(folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noon() -> DateTime<Utc> {
        "2027-01-01T12:00:00Z".parse().unwrap()
    }

    #[test]
    fn entries_survive_closing_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().join("private");
        let log = ActivityLog::open(&place).unwrap();
        log.record(noon(), "scope check", "my-lab", "allowed", &[])
            .unwrap();
        log.record(noon(), "scope check", "example.com", "refused", &[])
            .unwrap();
        drop(log);

        let entries = ActivityLog::open(&place).unwrap().latest(10).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].target, "example.com");
        assert_eq!(entries[1].time, "2027-01-01T12:00:00Z");
    }

    #[test]
    fn secrets_are_not_saved() {
        let log = ActivityLog::prepare(Connection::open_in_memory().unwrap()).unwrap();
        log.record(noon(), "login", "my-lab", "ok", &[("password", "hunter2")])
            .unwrap();
        let entry = &log.latest(1).unwrap()[0];
        assert_eq!(entry.details, "password=[hidden]");
    }

    #[test]
    fn a_newer_file_is_not_touched() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA user_version = 99").unwrap();
        assert!(matches!(
            ActivityLog::prepare(db),
            Err(LogError::TooNew(99))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn other_users_cannot_open_the_folder() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().join("private");
        ActivityLog::open(&place).unwrap();
        let mode = std::fs::metadata(&place).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }
}
