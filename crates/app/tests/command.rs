//! Runs the real program, the way you do in the terminal.

#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::{Command, Output};

fn run(folder: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ferrobreach"))
        .args(words)
        .current_dir(folder)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

#[test]
fn init_never_replaces_a_scope_file() {
    let folder = tempfile::tempdir().unwrap();
    assert!(run(folder.path(), &["init", "--lab"]).status.success());
    let first = std::fs::read_to_string(folder.path().join("scope.toml")).unwrap();

    let again = run(folder.path(), &["init", "--lab"]);
    assert!(!again.status.success());
    assert!(text(&again.stderr).contains("already exists"));
    let second = std::fs::read_to_string(folder.path().join("scope.toml")).unwrap();
    assert_eq!(first, second);
}

#[test]
fn nothing_works_without_a_scope_file() {
    let folder = tempfile::tempdir().unwrap();
    assert!(!run(folder.path(), &["check", "localhost"]).status.success());
}

#[test]
fn a_stranger_is_refused_and_the_log_shows_it() {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), &["init", "--lab"]);
    assert!(
        !run(folder.path(), &["check", "example.com"])
            .status
            .success()
    );
    let log = text(&run(folder.path(), &["log"]).stdout);
    assert!(log.contains("refused") && log.contains("example.com"));
}

#[test]
fn the_lab_is_allowed() {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), &["init", "--lab"]);
    let answer = run(folder.path(), &["check", "my-lab"]);
    assert!(answer.status.success(), "{}", text(&answer.stderr));
    assert!(text(&answer.stdout).contains("Allowed: my-lab"));

    let stranger = run(folder.path(), &["check", "example.com"]);
    assert!(text(&stranger.stderr).contains("not in your scope file"));
}

#[test]
fn a_typed_password_is_never_shown_or_saved() {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), &["init", "--lab"]);
    let answer = run(folder.path(), &["check", "https://me:hunter2@example.com"]);
    assert!(!answer.status.success());
    assert!(!text(&answer.stderr).contains("hunter2"));
    assert!(!text(&run(folder.path(), &["log"]).stdout).contains("hunter2"));
}

#[test]
fn a_scan_outside_the_scope_file_never_starts() {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), &["init", "--lab"]);
    for words in [
        vec!["scan", "example.com"],
        vec!["scan", "my-lab", "--ports", "9999"],
        vec!["scan", "my-lab", "--only", "no-such-check"],
    ] {
        let answer = run(folder.path(), &words);
        assert!(!answer.status.success(), "{words:?}");
        assert!(text(&answer.stderr).contains("Stopped"), "{words:?}");
    }
    let log = text(&run(folder.path(), &["log"]).stdout);
    assert!(!log.contains("connect") && !log.contains("GET"), "{log}");
}

/// Scan one port of the lab. Gives back only the part with the problems.
fn problems(port: &str) -> String {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), &["init", "--lab"]);
    let answer = run(folder.path(), &["scan", "my-lab", "--ports", port]);
    assert!(answer.status.success(), "{}", text(&answer.stderr));
    let all = text(&answer.stdout);
    let (start, _) = all.split_once("NOT CHECKED").unwrap();
    start.to_string()
}

#[test]
#[ignore = "needs the practice lab: docker compose -f lab/compose.yaml up -d --wait"]
fn lab_every_planted_mistake_is_found() {
    let weak = problems("8081");
    for planted in [
        "/.env",
        "/.git/HEAD",
        "/backup/",
        "/app.js",
        "/app.js.map",
        "/account",
        "session has no Secure",
        "session has no HttpOnly",
        "session has no SameSite",
        "the home page has no policy",
        "no frame-ancestors",
        "nosniff is missing",
        "nginx/",
    ] {
        assert!(weak.contains(planted), "missed {planted} in {weak}");
    }
    let https = problems("8444");
    assert!(https.contains("it has expired"), "{https}");
    assert!(https.contains("TLS 1.0 and TLS 1.1"), "{https}");
    assert!(problems("16379").contains("without a password"));
}

#[test]
#[ignore = "needs the practice lab: docker compose -f lab/compose.yaml up -d --wait"]
fn lab_the_repaired_site_gives_no_false_alarm() {
    let safe = problems("8082");
    assert!(
        safe.contains("Websites: 1") && safe.contains("PROBLEMS 0"),
        "{safe}"
    );
}
