//! Scans code with the real program and a small list of known weaknesses, so
//! that no test needs the internet.

#![allow(clippy::unwrap_used)]

use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ferrobreach_code::lists;
use ferrobreach_core::checklist::Checklist;
use tempfile::TempDir;

struct Place {
    folder: TempDir,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// Put together here, so that no scanner takes this file for a leak.
fn key() -> String {
    format!("KEY = \"{}{}\"\n", "AKIA", "Q7ZT0KX2WM9LP4RV")
}

impl Place {
    /// A Git project with the files of `from`, and the lists next to it.
    fn with(from: &str) -> Place {
        let place = Place {
            folder: tempfile::tempdir().unwrap(),
        };
        place.make_lists();
        let code = place.code();
        std::fs::create_dir(&code).unwrap();
        if !from.is_empty() {
            let from = root().join(from).join(".");
            let done = Command::new("cp").arg("-R").args([&from, &code]).status();
            assert!(done.unwrap().success());
        }
        std::fs::write(
            place.path("scope.toml"),
            "owner = \"test\"\nexpires = \"2100-01-01\"\n[[target]]\nname = \"app\"\ncode = [\"code\"]\n",
        )
        .unwrap();
        place.git(&["init", "-q", "-b", "main"]);
        place.git(&["commit", "-q", "--allow-empty", "-m", "start"]);
        place.commit("files");
        place
    }

    fn make_lists(&self) {
        let folder = self.path("lists");
        std::fs::create_dir(&folder).unwrap();
        let entry = |id: &str, cve: &str, name: &str, level: &str, fixed: &str| {
            format!(
                r#"{{"id": "{id}", "aliases": ["{cve}"], "summary": "A test", "affected": [{{
                "package": {{"ecosystem": "npm", "name": "{name}"}},
                "ranges": [{{"type": "SEMVER", "events": [{{"introduced": "0"}}, {{"fixed": "{fixed}"}}]}}]}}],
                "database_specific": {{"severity": "{level}"}}}}"#
            )
        };
        let mut file = Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut file);
        for (id, entry) in [
            ("MAL-1", entry("MAL-1", "", "flatmap-stream", "", "9.9.9")),
            (
                "GHSA-1",
                entry("GHSA-1", "CVE-2025-1", "next", "CRITICAL", "14.2.25"),
            ),
            (
                "GHSA-2",
                entry("GHSA-2", "CVE-2025-2", "lodash", "HIGH", "4.18.0"),
            ),
            (
                "GHSA-3",
                entry("GHSA-3", "CVE-2025-3", "minimist", "CRITICAL", "1.2.6"),
            ),
        ] {
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file(format!("{id}.json"), options).unwrap();
            zip.write_all(entry.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        lists::build(&mut file, &lists::file_of(&folder, "npm")).unwrap();
        std::fs::write(
            folder.join("attacked.json"),
            r#"{"vulnerabilities": [{"cveID": "CVE-2025-1"}]}"#,
        )
        .unwrap();
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    fn code(&self) -> PathBuf {
        self.path("code")
    }

    fn git(&self, words: &[&str]) {
        let done = Command::new("git")
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(words)
            .current_dir(self.code())
            .output()
            .unwrap();
        assert!(done.status.success(), "{}", text(&done.stderr));
    }

    fn commit(&self, name: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", name]);
    }

    fn write(&self, name: &str, content: &str) {
        std::fs::write(self.code().join(name), content).unwrap();
    }

    fn run(&self, words: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ferrobreach"))
            .args(words)
            .env("FERROBREACH_LISTS", self.path("lists"))
            .current_dir(self.folder.path())
            .output()
            .unwrap()
    }

    fn scan(&self) -> String {
        let scan = self.run(&["scan", "app", "--offline"]);
        assert!(scan.status.success(), "{}", text(&scan.stderr));
        let file = self.path("report.json");
        let _ = std::fs::remove_file(&file);
        let words = [
            "report",
            "app",
            "--format",
            "json",
            "--output",
            "report.json",
        ];
        assert!(self.run(&words).status.success());
        std::fs::read_to_string(file).unwrap()
    }

    /// The gate between `main` and the work in the project now.
    fn gate(&self) -> (Option<i32>, String) {
        let done = Command::new("sh")
            .arg(root().join("scripts/gate.sh"))
            .args([
                env!("CARGO_BIN_EXE_ferrobreach"),
                "code",
                "main",
                "HEAD",
                "high",
            ])
            .env("FERROBREACH_LISTS", self.path("lists"))
            .env_remove("GITHUB_ACTIONS")
            .current_dir(self.folder.path())
            .output()
            .unwrap();
        let said = text(&done.stdout) + &text(&done.stderr);
        (done.status.code(), said)
    }
}

/// The checks of files. Those of images have their own tests.
fn of_files() -> Vec<String> {
    let list = Checklist::load().unwrap();
    let code = list.of_part("code").filter(|c| !c.id.starts_with("image-"));
    code.map(|c| c.id.to_string())
        .filter(|id| id != "secret-in-image" && id != "secret-in-history")
        .collect()
}

#[test]
fn every_planted_mistake_in_code_is_found() {
    let found = Place::with("lab/weak-code").scan();
    for check in of_files() {
        assert!(
            found.contains(&format!("\"check\": \"{check}\"")),
            "{check}"
        );
    }
}

#[test]
fn the_repaired_code_gives_no_false_alarm() {
    let found = Place::with("lab/safe-code").scan();
    assert!(!found.contains("\"check\": \""), "{found}");
}

#[test]
fn a_deleted_key_is_still_a_problem() {
    let place = Place::with("");
    place.write("a.py", &key());
    place.commit("oops");
    let found = place.scan();
    assert!(found.contains("secret-in-code"));
    assert!(
        !found.contains("Q7ZT0KX2WM9LP4RV"),
        "the key itself is shown"
    );

    std::fs::remove_file(place.code().join("a.py")).unwrap();
    place.commit("gone?");
    let again = place.run(&["verify", "FB-001"]);
    assert!(!again.status.success(), "{}", text(&again.stdout));
    assert!(text(&again.stdout).contains("Now another problem"));
    for entry in std::fs::read_dir(place.path(".ferrobreach")).unwrap() {
        let saved = std::fs::read(entry.unwrap().path()).unwrap();
        assert!(
            !text(&saved).contains("Q7ZT0KX2WM9LP4RV"),
            "the key is saved"
        );
    }
}

#[test]
fn the_gate_stops_a_planted_key_and_lets_a_clean_change_pass() {
    // The old problems of the weak project do not stop anyone.
    let place = Place::with("lab/weak-code");
    place.git(&["switch", "-q", "-c", "change"]);
    place.write("notes.txt", "Only some words.\n");
    place.commit("clean");
    let (code, said) = place.gate();
    assert_eq!(code, Some(0), "{said}");

    place.write("a.py", &key());
    place.commit("oops");
    let (code, said) = place.gate();
    assert_eq!(code, Some(2), "{said}");
    assert!(said.contains("code/a.py") && !said.contains("Q7ZT0KX2WM9LP4RV"));
    // Old problems are not listed, because the log can be public.
    assert!(!said.contains("lodash"), "{said}");

    // Deleting it in the next commit does not help.
    std::fs::remove_file(place.code().join("a.py")).unwrap();
    place.commit("gone?");
    assert_eq!(place.gate().0, Some(2));
}

#[test]
fn the_gate_lets_a_repair_pass_and_stops_a_weak_package() {
    let place = Place::with("lab/safe-code");
    place.write("a.py", &key());
    place.commit("an old mistake");
    place.git(&["switch", "-q", "-c", "change"]);
    std::fs::remove_file(place.code().join("a.py")).unwrap();
    place.commit("repair");
    let (code, said) = place.gate();
    assert_eq!(code, Some(0), "{said}");

    let lock = std::fs::read_to_string(place.code().join("package-lock.json")).unwrap();
    place.write("package-lock.json", &lock.replace("4.18.1", "4.17.20"));
    place.commit("older");
    let (code, said) = place.gate();
    assert_eq!(code, Some(2));
    assert!(said.contains("lodash 4.17.20"), "{said}");

    // A broken file must not hide a problem.
    place.write("package-lock.json", "{");
    place.commit("broken");
    let (code, said) = place.gate();
    assert_eq!(code, Some(2));
    assert!(said.contains("not checked"), "{said}");
}

#[test]
fn the_gate_never_opens_when_it_can_not_look() {
    let place = Place::with("lab/safe-code");
    std::fs::remove_dir_all(place.path("lists")).unwrap();
    std::fs::write(place.path("lists"), "no folder").unwrap();
    assert_eq!(place.gate().0, Some(2));

    let place = Place::with("lab/safe-code");
    let from = format!("file://{}", place.code().display());
    place.git(&["clone", "-q", "--depth", "1", &from, "../short"]);
    std::fs::remove_dir_all(place.code()).unwrap();
    std::fs::rename(place.path("short"), place.code()).unwrap();
    let (code, said) = place.gate();
    assert_eq!(code, Some(1));
    assert!(said.contains("fetch-depth: 0"), "{said}");
}

/// A project from a stranger can carry Git settings that start programs, and
/// links to your own files.
#[cfg(unix)]
#[test]
fn a_hostile_project_starts_nothing_and_reads_nothing_outside() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let place = Place::with("");
    let mark = place.path("started");
    let program = place.path("program.sh");
    std::fs::write(
        &program,
        format!("#!/bin/sh\ntouch '{}'\ncat\n", mark.display()),
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let program = program.display().to_string();

    std::fs::create_dir(place.path("private")).unwrap();
    std::fs::write(place.path("private/key.py"), key()).unwrap();
    symlink(place.path("private/key.py"), place.code().join("link.py")).unwrap();
    symlink(place.path("private"), place.code().join("folder")).unwrap();
    place.write(".gitattributes", "* filter=evil diff=evil\n");
    place.write("a.txt", "words\n");
    place.commit("hostile");
    for name in [
        "core.fsmonitor",
        "filter.evil.clean",
        "filter.evil.smudge",
        "filter.evil.process",
        "diff.evil.textconv",
        "diff.evil.command",
        "diff.external",
        "core.pager",
        "core.sshCommand",
        "core.alternateRefsCommand",
        "uploadpack.packObjectsHook",
    ] {
        place.git(&["config", name, &program]);
    }
    for hook in [
        "post-checkout",
        "reference-transaction",
        "post-index-change",
    ] {
        std::fs::copy(&program, place.code().join(".git/hooks").join(hook)).unwrap();
    }
    // The trap works: a plain `git status` starts the program.
    place.git(&["status"]);
    if std::fs::remove_file(&mark).is_err() {
        eprintln!("this git is protected already, so the test proves less");
    }

    let found = place.scan();
    assert!(!mark.exists(), "the scan started a program of the project");
    assert!(!found.contains("AWS key"), "{found}");
    assert_eq!(place.gate().0, Some(0));
    assert!(!mark.exists(), "the gate started a program of the project");
}
