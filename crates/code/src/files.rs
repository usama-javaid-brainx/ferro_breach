//! The files of a code folder. Nothing outside the folder is ever opened.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use ferrobreach_core::results::Results;
use ferrobreach_core::scope::AllowedFolder;

use crate::git::Git;

/// Bigger files are data, not code.
pub const MOST_BYTES: u64 = 5 * 1024 * 1024;
/// Lock files of big projects are bigger than any code file.
pub const MOST_LOCK_BYTES: u64 = 100 * 1024 * 1024;
const MOST_FILES: usize = 200_000;
/// How deep folders may lie in each other.
const MOST_DEPTH: usize = 60;

/// Folders with code from others, or with results of a build. They are only
/// skipped when the folder is not in Git. With Git, Git knows best.
const SKIPPED: [&str; 12] = [
    ".git",
    "node_modules",
    "vendor",
    "target",
    "dist",
    "build",
    ".next",
    ".venv",
    "venv",
    "__pycache__",
    "tmp",
    "coverage",
];

/// Pictures, fonts and archives hold no readable text.
const NO_TEXT: [&str; 24] = [
    "png", "jpg", "jpeg", "gif", "webp", "ico", "avif", "woff", "woff2", "ttf", "otf", "eot",
    "pdf", "zip", "gz", "tgz", "bz2", "xz", "jar", "mp3", "mp4", "mov", "webm", "wasm",
];

pub struct Folder {
    /// The last part of the path. Every result begins with it.
    pub name: String,
    root: PathBuf,
    /// Paths from the folder on, with `/`.
    pub files: Vec<String>,
    pub git: Option<Git>,
    /// Parts that the owner left out in the scope file.
    pub skipped: Vec<String>,
    /// What could not be looked at, and why: a path or nothing, and a reason.
    pub trouble: Vec<(String, String)>,
}

/// Why a file was not read.
#[derive(Debug, PartialEq)]
pub enum Unread {
    /// A link, a folder or a special file. There is nothing to read.
    NoFile,
    TooBig,
    Failed(String),
}

impl Folder {
    pub fn open(ticket: &AllowedFolder) -> Folder {
        let root = ticket.path().to_path_buf();
        let mut folder = Folder {
            name: ticket.name(),
            files: Vec::new(),
            git: None,
            trouble: Vec::new(),
            skipped: ticket.skipped().to_vec(),
            root,
        };
        match Git::open(&folder.root) {
            Ok(Some(git)) => match git.files() {
                // Also without any file today, the history can hold a key.
                Ok(files) if !files.is_empty() || folder.root.join(".git").exists() => {
                    folder.files = files;
                    folder.git = Some(git);
                }
                Ok(_) => {
                    // Files here mean that a bigger project ignores this folder.
                    folder.walk(&folder.root.clone(), "", 0);
                    if folder.files.is_empty() {
                        folder.git = Some(git);
                    }
                }
                Err(why) => folder.trouble.push((String::new(), why)),
            },
            Ok(None) => {}
            Err(why) => folder.trouble.push((String::new(), why)),
        }
        if folder.git.is_none() && folder.files.is_empty() {
            folder.walk(&folder.root.clone(), "", 0);
        }
        let mut files = std::mem::take(&mut folder.files);
        files.retain(|path| !folder.is_skipped(path));
        folder.files = files;
        folder.files.sort();
        if folder.files.len() > MOST_FILES {
            folder.files.truncate(MOST_FILES);
            let why = format!("it has more than {MOST_FILES} files. I read only the first ones");
            folder.trouble.push((String::new(), why));
        }
        folder
    }

    pub fn is_skipped(&self, path: &str) -> bool {
        self.skipped.iter().any(|part| {
            let rest = path.strip_prefix(part.as_str());
            rest.is_some_and(|r| r.is_empty() || r.starts_with('/'))
        })
    }

    fn walk(&mut self, folder: &Path, before: &str, depth: usize) {
        let entries = match std::fs::read_dir(folder) {
            Ok(entries) if depth <= MOST_DEPTH => entries,
            Ok(_) => {
                return self
                    .trouble
                    .push((before.into(), "too many folders".into()));
            }
            Err(e) => return self.trouble.push((before.into(), e.to_string())),
        };
        for entry in entries {
            let (entry, kind) = match entry.and_then(|e| e.file_type().map(|kind| (e, kind))) {
                Ok(both) => both,
                Err(e) => {
                    self.trouble.push((before.into(), e.to_string()));
                    continue;
                }
            };
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = format!("{before}{name}");
            // file_type does not follow links, so a link never leads outside.
            if kind.is_dir() && !SKIPPED.contains(&name.as_str()) {
                self.walk(&entry.path(), &format!("{path}/"), depth + 1);
            } else if kind.is_file() && self.files.len() <= MOST_FILES {
                self.files.push(path);
            }
        }
    }

    /// `my-shop/config/app.rb`
    pub fn place(&self, path: &str) -> String {
        format!("{}/{path}", self.name)
    }

    pub fn read(&self, path: &str, most: u64) -> Result<Vec<u8>, Unread> {
        let failed = |e: std::io::Error| Unread::Failed(e.to_string());
        let full = self.root.join(path);
        let about = match full.symlink_metadata() {
            Ok(about) => about,
            // Git still knows it, but it was deleted.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(Unread::NoFile),
            Err(e) => return Err(failed(e)),
        };
        // A folder on the way could be a link that leads outside.
        let real = full.canonicalize().map_err(failed)?;
        if !about.is_file() || !real.starts_with(&self.root) {
            return Err(Unread::NoFile);
        }
        if about.len() > most {
            return Err(Unread::TooBig);
        }
        let mut bytes = Vec::new();
        let file = File::open(real).map_err(failed)?;
        // The file can grow while it is read.
        file.take(most).read_to_end(&mut bytes).map_err(failed)?;
        Ok(bytes)
    }

    /// A file as text. Trouble is written down, and then there is no text.
    pub fn text(&mut self, path: &str, most: u64) -> Option<String> {
        match self.read(path, most) {
            Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
            Err(Unread::NoFile) => None,
            Err(Unread::TooBig) => {
                self.trouble.push((path.to_string(), "too big".to_string()));
                None
            }
            Err(Unread::Failed(why)) => {
                self.trouble.push((path.to_string(), why));
                None
            }
        }
    }

    /// Write down the trouble. Checks without any result found nothing to read.
    pub fn finish(&mut self, checks: &[&'static str], nothing: &str, results: &mut Results) {
        for (place, why) in self.take_trouble() {
            for check in checks {
                results.not_checked(check, &place, &why);
            }
        }
        for check in checks {
            results.does_not_apply_if_quiet(check, &self.place(""), nothing);
        }
    }

    /// Trouble that came up since the last call, as full places.
    pub fn take_trouble(&mut self) -> Vec<(String, String)> {
        let all = std::mem::take(&mut self.trouble);
        all.into_iter()
            .map(|(path, why)| (self.place(&path), why))
            .collect()
    }
}

/// The last part of a path, in small letters.
pub fn file_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_lowercase()
}

pub fn ending(path: &str) -> String {
    let name = file_name(path);
    name.rsplit_once('.')
        .map_or(String::new(), |(_, end)| end.to_string())
}

pub fn can_hold_text(path: &str) -> bool {
    !NO_TEXT.contains(&ending(path).as_str())
}

/// Programs and pictures have zero bytes near the start.
pub fn is_text(bytes: &[u8]) -> bool {
    !bytes.iter().take(8000).any(|b| *b == 0)
}
