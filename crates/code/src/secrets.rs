//! Keys and passwords in your files and in the Git history.
//!
//! The same key often stands in many files and versions. It is one problem, and
//! its place is where it came in first. So it keeps its number when the file is
//! moved or the key is deleted later.

use std::collections::HashMap;

use ferrobreach_core::keys::{Key, fixed_keys, in_words, named_secrets};
use ferrobreach_core::results::{Certainty, Results};

use crate::files::{Folder, MOST_BYTES, can_hold_text, ending, file_name, is_text};

const NOW: &str = "secret-in-code";
const BEFORE: &str = "secret-in-history";

struct Leak {
    what: &'static str,
    certainty: Certainty,
    /// Where it came in first.
    path: String,
    line: usize,
    commit: Option<String>,
    /// Files that hold it today.
    today: Vec<(String, usize)>,
}

#[derive(Default)]
struct Leaks {
    list: Vec<Leak>,
    /// From the key itself to its place in the list. It never leaves the memory.
    by_value: HashMap<String, usize>,
}

impl Leaks {
    fn add(&mut self, key: Key, path: &str, commit: Option<&str>) {
        let next = self.list.len();
        let i = *self.by_value.entry(key.value).or_insert(next);
        if i == next {
            self.list.push(Leak {
                what: key.what,
                certainty: key.certainty,
                path: path.to_string(),
                line: key.line,
                commit: commit.map(|c| c.to_string()),
                today: Vec::new(),
            });
        }
        // A fixed form says more than a name next to a random value.
        if self.list[i].certainty == Certainty::Possible && key.certainty == Certainty::Proven {
            self.list[i].what = key.what;
            self.list[i].certainty = key.certainty;
        }
        if commit.is_none() && !self.list[i].today.iter().any(|(p, _)| p == path) {
            self.list[i].today.push((path.to_string(), key.line));
        }
    }
}

pub fn check(folder: &mut Folder, results: &mut Results) {
    if !results.wants(&[NOW, BEFORE]) {
        return;
    }
    let mut leaks = Leaks::default();
    let mut unclear = history(folder, &mut leaks);
    for path in folder.files.clone() {
        if !can_hold_text(&path) || is_of_others(&path) {
            continue;
        }
        let Some(text) = folder.text(&path, MOST_BYTES) else {
            continue;
        };
        for key in keys_in(&path, text.as_bytes()) {
            leaks.add(key, &path, None);
        }
    }
    unclear.extend(folder.take_trouble().into_iter().map(|t| (NOW, t.0, t.1)));
    report(folder, leaks, results);
    for check in [NOW, BEFORE] {
        let mut quiet = true;
        for (_, place, why) in unclear.iter().filter(|(c, ..)| *c == check) {
            quiet = false;
            results.not_checked(check, place, why);
        }
        if quiet && folder.git.is_none() && check == BEFORE {
            results.does_not_apply(check, &folder.place(""), "this folder is not in Git");
        } else if quiet {
            results.passed_if_quiet(check, &folder.place(""));
        }
    }
}

type Unclear = (&'static str, String, String);

fn history(folder: &Folder, leaks: &mut Leaks) -> Vec<Unclear> {
    let all = folder.place("");
    let Some(git) = &folder.git else {
        return Vec::new();
    };
    let mut unclear = Vec::new();
    let mut tell = |why: String| unclear.push((BEFORE, all.clone(), why));
    if git.is_shallow() {
        tell(
            "this copy has only a part of the history. Get the rest with: git fetch --unshallow"
                .into(),
        );
    }
    let versions = match git.history() {
        Ok(versions) => versions,
        Err(why) => {
            tell(why);
            return unclear;
        }
    };
    let versions: Vec<_> = versions
        .into_iter()
        .filter(|v| can_hold_text(&v.path) && !is_of_others(&v.path) && !folder.is_skipped(&v.path))
        .collect();
    let read = git.read(&versions, MOST_BYTES, |version, bytes| {
        for key in keys_in(&version.path, bytes) {
            leaks.add(key, &version.path, Some(&version.commit));
        }
    });
    match read {
        Ok(unread) => {
            if unread.over_limit {
                tell("the history is very big. I read only the first part".into());
            }
            if unread.missing > 0 {
                tell(format!(
                    "{} old files are missing in this copy",
                    unread.missing
                ));
            }
            if unread.too_big > 0 {
                tell(format!("{} old files were too big", unread.too_big));
            }
        }
        Err(why) => tell(why),
    }
    unclear
}

/// All keys in one file, also used for the files of a Docker image.
pub fn keys_in(path: &str, bytes: &[u8]) -> Vec<Key> {
    if !is_text(bytes) {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(bytes);
    let mut keys: Vec<Key> = fixed_keys(&text)
        .into_iter()
        .filter(|key| !key.only_header)
        .collect();
    let name = file_name(path);
    if name == "master.key" && text.trim().len() == 32 {
        keys.push(Key {
            what: "Rails master key",
            certainty: Certainty::Proven,
            value: text.trim().to_string(),
            line: 1,
            only_header: false,
        });
    }
    if may_hold_named(path) {
        let plain = name.starts_with(".env")
            || matches!(
                ending(path).as_str(),
                "yml" | "yaml" | "properties" | "ini" | "conf" | "cfg" | "toml" | "tfvars" | "env"
            );
        for key in named_secrets(&text, plain) {
            // The same value can also have a fixed form, which says more.
            if !keys
                .iter()
                .any(|k| k.value.contains(&key.value) || key.value.contains(&k.value))
            {
                keys.push(key);
            }
        }
    }
    keys
}

/// Installed packages that were saved in Git. They bring the practice keys of
/// other people.
fn is_of_others(path: &str) -> bool {
    ["node_modules/", "bower_components/", "site-packages/"]
        .iter()
        .any(|folder| path.starts_with(folder) || path.contains(&format!("/{folder}")))
}

/// Tests and examples are full of invented passwords, and lock files of
/// random text. There, only keys with a fixed form count.
fn may_hold_named(path: &str) -> bool {
    let path = format!("/{}", path.to_lowercase());
    let name = file_name(&path);
    let practice = [
        "/test",
        "/spec",
        "__tests__",
        "/fixture",
        "/example",
        "/docs/",
        "/mock",
        "/node_modules/",
        "/vendor/",
        "/site-packages/",
        "/locale",
    ];
    !practice.iter().any(|word| path.contains(word))
        && !["example", "sample", "test.", ".spec.", "template"]
            .iter()
            .any(|word| name.contains(word))
        && !["lock", "lockb", "map", "svg", "md", "csv", "sum"].contains(&ending(&path).as_str())
        && !name.contains("lock.")
        && !name.contains("-lock")
        && !name.contains(".min.")
}

fn report(folder: &Folder, leaks: Leaks, results: &mut Results) {
    let mut used: HashMap<String, usize> = HashMap::new();
    for leak in leaks.list {
        let since = match (&leak.commit, &folder.git) {
            (Some(commit), _) => format!(", commit {}", commit.get(..10).unwrap_or(commit)),
            (None, Some(_)) => ", not in Git yet".to_string(),
            (None, None) => String::new(),
        };
        let mut place = folder.place(&format!("{}: {}{since}", leak.path, leak.what));
        // Two different keys of one kind in the same file.
        let count = used.entry(place.clone()).or_insert(0);
        *count += 1;
        if *count > 1 {
            place.push_str(&format!(", number {count}"));
        }
        let Some((first, line)) = leak.today.first() else {
            let saw = format!(
                "line {}: {} was here. It is deleted now, but everyone with a copy of the \
                 project can still read it in the history",
                leak.line,
                in_words(leak.what)
            );
            results.problem(BEFORE, &place, &saw, leak.certainty);
            continue;
        };
        let mut saw = format!("line {line}: {}", in_words(leak.what));
        if *first != leak.path {
            saw.push_str(&format!(", now in {first}"));
        }
        match leak.today.len() - 1 {
            0 => {}
            1 => saw.push_str(", and in 1 more file"),
            more => saw.push_str(&format!(", and in {more} more files")),
        }
        saw.push_str(". I did not test if it still works");
        results.problem(NOW, &place, &saw, leak.certainty);
    }
}
