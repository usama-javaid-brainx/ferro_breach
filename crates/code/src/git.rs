//! Reading a Git project with the `git` program.
//!
//! A project can carry its own Git settings, and some of them start programs.
//! So only commands that read are used, every setting that could start
//! something is off, and nothing is ever fetched from the internet.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// All text of the history together. A bigger project is read in part.
const MOST_HISTORY: u64 = 8 * 1024 * 1024 * 1024;

pub struct Git {
    root: PathBuf,
}

/// One version of one file in the history.
pub struct Version {
    pub commit: String,
    pub path: String,
    object: String,
}

impl Git {
    /// `None` when the folder is not in Git.
    pub fn open(root: &Path) -> Result<Option<Git>, String> {
        let git = Git {
            root: root.to_path_buf(),
        };
        let asked = git
            .command(&["rev-parse", "--is-inside-work-tree"])
            .output();
        let answer = match asked {
            Ok(answer) => answer,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return if root.join(".git").exists() {
                    Err("the program git is not installed, so the history was not read".into())
                } else {
                    Ok(None)
                };
            }
            Err(e) => return Err(format!("git does not start: {e}")),
        };
        if answer.status.success() {
            return Ok(Some(git));
        }
        let why = String::from_utf8_lossy(&answer.stderr);
        if why.contains("not a git repository") {
            return Ok(None);
        }
        Err(first_line(&why))
    }

    fn command(&self, words: &[&str]) -> Command {
        let mut git = Command::new("git");
        for setting in [
            "core.fsmonitor=false",
            "core.hooksPath=/dev/null",
            "protocol.allow=never",
            "core.quotePath=false",
        ] {
            git.args(["-c", setting]);
        }
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            "GIT_NAMESPACE",
            "GIT_EXTERNAL_DIFF",
        ] {
            git.env_remove(name);
        }
        git.env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .args(words);
        git
    }

    fn ask(&self, words: &[&str]) -> Result<Vec<u8>, String> {
        let answer = self.command(words).output().map_err(|e| e.to_string())?;
        if answer.status.success() {
            Ok(answer.stdout)
        } else {
            Err(first_line(&String::from_utf8_lossy(&answer.stderr)))
        }
    }

    /// Files that are in Git, and new ones that Git does not ignore.
    pub fn files(&self) -> Result<Vec<String>, String> {
        let list = self.ask(&[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--deduplicate",
        ])?;
        Ok(names(&list))
    }

    /// Is this only a part of the history?
    pub fn is_shallow(&self) -> bool {
        let answer = self.ask(&["rev-parse", "--is-shallow-repository"]);
        answer.is_ok_and(|a| a.starts_with(b"true"))
    }

    /// Every version of every file in this folder, the oldest first, from all
    /// branches.
    pub fn history(&self) -> Result<Vec<Version>, String> {
        let mut list = vec!["rev-list", "--reverse", "--topo-order", "--all"];
        // Without any commit there is no HEAD. A loose HEAD is in no branch.
        if self.ask(&["rev-parse", "--verify", "-q", "HEAD"]).is_ok() {
            list.push("HEAD");
        }
        let commits = self.ask(&list)?;
        let words = [
            "diff-tree",
            "--stdin",
            "-r",
            "--root",
            "-m",
            "--no-renames",
            "--relative",
            "--diff-filter=AMT",
            "--no-abbrev",
            "-z",
        ];
        let mut versions = Vec::new();
        let mut seen = std::collections::HashSet::new();
        self.talk(&words, commits, |answer| {
            let mut commit = String::new();
            let mut change: Option<(bool, String)> = None;
            for word in answer.split(0) {
                let word = word.map_err(|e| e.to_string())?;
                let word = String::from_utf8_lossy(&word).into_owned();
                if let Some((is_file, object)) = change.take() {
                    if is_file && seen.insert((object.clone(), word.clone())) {
                        versions.push(Version {
                            commit: commit.clone(),
                            path: word,
                            object,
                        });
                    }
                } else if let Some(rest) = word.strip_prefix(':') {
                    // ":100644 100644 old new M"
                    let parts: Vec<&str> = rest.split(' ').collect();
                    let [_, mode, _, object, _] = parts[..] else {
                        return Err("git gave an answer that I don't understand".into());
                    };
                    change = Some((mode.starts_with("100"), object.to_string()));
                } else if !word.is_empty() {
                    commit = word.trim().to_string();
                }
            }
            Ok(())
        })?;
        Ok(versions)
    }

    /// Read these versions one after the other. `use_it` gets each text.
    ///
    /// Gives back what was not read: too big, missing, or over the limit.
    pub fn read(
        &self,
        versions: &[Version],
        most: u64,
        mut use_it: impl FnMut(&Version, &[u8]),
    ) -> Result<Unread, String> {
        let mut unread = Unread::default();
        let mut questions = Vec::new();
        for version in versions {
            questions.extend_from_slice(version.object.as_bytes());
            questions.push(b'\n');
        }
        self.talk(&["cat-file", "--batch"], questions, |answer| {
            let mut total = 0;
            let failed = |e: std::io::Error| e.to_string();
            for version in versions {
                let mut head = String::new();
                answer.read_line(&mut head).map_err(failed)?;
                let parts: Vec<&str> = head.split_whitespace().collect();
                let size = match parts[..] {
                    [_, "blob", size] => size.parse::<u64>().ok(),
                    [_, "missing"] => {
                        unread.missing += 1;
                        continue;
                    }
                    _ => None,
                };
                let Some(size) = size else {
                    return Err("git gave an answer that I don't understand".into());
                };
                total += size;
                if total > MOST_HISTORY {
                    unread.over_limit = true;
                    return Ok(());
                }
                if size > most {
                    unread.too_big += 1;
                    let mut skipped = answer.take(size + 1);
                    std::io::copy(&mut skipped, &mut std::io::sink()).map_err(failed)?;
                    continue;
                }
                let mut bytes = Vec::new();
                answer
                    .take(size + 1)
                    .read_to_end(&mut bytes)
                    .map_err(failed)?;
                bytes.pop();
                use_it(version, &bytes);
            }
            Ok(())
        })?;
        Ok(unread)
    }

    /// Send text to git and read its answer at the same time. One after the
    /// other, both sides could wait for ever.
    fn talk(
        &self,
        words: &[&str],
        question: Vec<u8>,
        read: impl FnOnce(&mut BufReader<std::process::ChildStdout>) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut child = self
            .command(words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err("git does not listen".into());
        };
        let writer = std::thread::spawn(move || {
            // When git stops early, the status below says so.
            let _ = input.write_all(&question);
        });
        let mut output = BufReader::with_capacity(1 << 16, output);
        let done = read(&mut output);
        // Close the pipe, so that git ends when we stopped in the middle.
        drop(output);
        let _ = writer.join();
        let status = child.wait().map_err(|e| e.to_string())?;
        done?;
        // A full limit closes the pipe early. That is no mistake of git.
        if status.code().is_some_and(|code| code != 0) {
            return Err("git stopped with an error".into());
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct Unread {
    pub too_big: usize,
    pub missing: usize,
    pub over_limit: bool,
}

fn names(list: &[u8]) -> Vec<String> {
    list.split(|b| *b == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect()
}

fn first_line(text: &str) -> String {
    let line = text.lines().next().unwrap_or("git gave no reason");
    line.chars().take(200).collect()
}
