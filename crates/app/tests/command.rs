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
        safe.contains("1 website,") && safe.contains("PROBLEMS 0"),
        "{safe}"
    );
}

/// Stops the container also when the test fails.
struct Front(String);

impl Drop for Front {
    fn drop(&mut self) {
        let _ = Command::new("docker").args(["rm", "-f", &self.0]).output();
    }
}

/// An Nginx in front of the weak app, with these extra lines.
fn front(folder: &Path, lines: &str) -> Front {
    use std::os::unix::fs::PermissionsExt;
    let conf = format!(
        "server {{ listen 80;\n{lines}\nlocation / {{ proxy_pass http://weak-app; }}\n}}\n"
    );
    let file = folder.join("front.conf");
    std::fs::write(&file, conf).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    let mount = format!("{}:/etc/nginx/conf.d/default.conf:ro", file.display());
    let name = "ferrobreach-test-front";
    let _ = Command::new("docker").args(["rm", "-f", name]).output();
    let started = Command::new("docker")
        .args(["run", "-d", "--name", name])
        .args(["--network", "ferrobreach-lab_default"])
        .args(["-p", "127.0.0.1:8083:80", "-v", &mount])
        .arg("nginx:1.31.11-alpine")
        .output()
        .unwrap();
    assert!(started.status.success(), "{}", text(&started.stderr));
    std::thread::sleep(std::time::Duration::from_secs(1));
    Front(name.to_string())
}

/// The Nginx code of one fix card, exactly as a person would copy it.
fn nginx_fix(check: &str) -> String {
    let file = format!("{}/../../checks/{check}.toml", env!("CARGO_MANIFEST_DIR"));
    let card = std::fs::read_to_string(file).unwrap();
    let (_, part) = card.split_once("with = \"Nginx\"").unwrap();
    let (_, code) = part.split_once("code = '''").unwrap();
    code.split_once("'''").unwrap().0.trim().to_string()
}

#[test]
#[ignore = "needs the practice lab: docker compose -f lab/compose.yaml up -d --wait"]
fn lab_the_fix_cards_really_repair_the_site() {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), &["init", "--lab"]);
    let scope = folder.path().join("scope.toml");
    let allowed = std::fs::read_to_string(&scope).unwrap();
    std::fs::write(&scope, allowed.replace("8081, 8082", "8083")).unwrap();

    let checks = [
        "private-file",
        "version-shown",
        "content-type-guess",
        "framing",
        "csp-missing",
        "source-map",
        "cookie-secure",
        "cookie-httponly",
        "cookie-samesite",
    ];
    let only = checks.join(",");
    let scan = ["scan", "my-lab", "--ports", "8083", "--only", &only];
    let report = ["report", "--format", "csv", "--output"];

    let weak = front(folder.path(), "");
    assert!(run(folder.path(), &scan).status.success());
    drop(weak);
    run(folder.path(), &[&report[..], &["before.csv"]].concat());
    let before = std::fs::read_to_string(folder.path().join("before.csv")).unwrap();
    assert!(
        before.matches("\"Open\"").count() >= checks.len(),
        "{before}"
    );

    let mut lines: Vec<String> = checks.iter().map(|c| nginx_fix(c)).collect();
    lines.dedup(); // one line repairs all three cookie problems
    let lines = lines.join("\n");
    // The card says: first watch, then remove -Report-Only.
    let _safe = front(folder.path(), &lines.replace("-Report-Only", ""));
    let verify = run(folder.path(), &["verify", "1"]);
    assert!(verify.status.success(), "{}", text(&verify.stdout));
    assert!(text(&verify.stdout).contains("Fixed"));
    assert!(run(folder.path(), &scan).status.success());
    run(folder.path(), &[&report[..], &["after.csv"]].concat());
    let after = std::fs::read_to_string(folder.path().join("after.csv")).unwrap();
    assert!(!after.contains("\"Open\""), "{after}");
}

#[test]
#[ignore = "needs the practice lab: docker compose -f lab/compose.yaml up -d --wait"]
fn lab_verify_without_an_answer_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), &["init", "--lab"]);
    let only = ["--ports", "8081", "--only", "private-file"];
    run(folder.path(), &[&["scan", "my-lab"][..], &only].concat());
    // The permission for this port is gone, so the place can't be visited.
    let scope = folder.path().join("scope.toml");
    let allowed = std::fs::read_to_string(&scope).unwrap();
    std::fs::write(&scope, allowed.replace("8081, ", "")).unwrap();
    let verify = run(folder.path(), &["verify", "FB-001"]);
    assert!(!verify.status.success());
    assert!(text(&verify.stderr).contains("no longer in your scope file"));
    let list = text(&run(folder.path(), &["view"]).stdout);
    assert!(list.contains("FB-001"), "it must stay open: {list}");
}

#[test]
fn results_need_a_scan_first() {
    let folder = tempfile::tempdir().unwrap();
    for words in [
        vec!["view"],
        vec!["report"],
        vec!["fix", "FB-001"],
        vec!["delete", "x"],
    ] {
        let answer = run(folder.path(), &words);
        assert!(!answer.status.success(), "{words:?}");
    }
}
