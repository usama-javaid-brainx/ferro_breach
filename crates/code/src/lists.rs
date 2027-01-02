//! The public lists of known weaknesses: OSV, and the CISA list of weaknesses
//! that attackers use today.
//!
//! The whole list is downloaded and compared on this computer. So nobody
//! learns which packages you use.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::packages::{World, tidy};

const OSV: &str = "https://osv-vulnerabilities.storage.googleapis.com";
/// The official copy of the CISA list on GitHub.
const ATTACKED: &str = "https://raw.githubusercontent.com/cisagov/kev-data/develop/known_exploited_vulnerabilities.json";

/// A newer list is fetched after one day.
const FRESH: Duration = Duration::from_secs(24 * 60 * 60);
/// Without internet, an older list still helps. After this it may miss too much.
const USABLE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// A list that its makers forgot would call every newer weakness fine.
const FORGOTTEN: Duration = Duration::from_secs(30 * 24 * 60 * 60);

const MOST_DOWNLOAD: u64 = 3 * 1024 * 1024 * 1024;
const MOST_ENTRY: u64 = 64 * 1024 * 1024;
/// Change it when the tables change. Then the lists are fetched again.
const TABLES: &str = "2";

pub type WriteLog<'a> = dyn Fn(&str, &str) -> Result<(), String> + 'a;

/// How bad, as the people who wrote the entry say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rank {
    Unknown,
    Low,
    Medium,
    High,
    Critical,
    /// The package was made to attack people.
    Harmful,
}

impl Rank {
    pub fn word(self) -> &'static str {
        match self {
            Rank::Unknown => "not rated",
            Rank::Low => "low",
            Rank::Medium => "medium",
            Rank::High => "high",
            Rank::Critical => "critical",
            Rank::Harmful => "made to attack people",
        }
    }
}

/// One known weakness of one package.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Advisory {
    pub id: String,
    /// Other names of the same weakness, such as its CVE number.
    pub aliases: Vec<String>,
    pub summary: String,
    pub rank: Rank,
    pub ranges: Vec<Vec<Event>>,
    pub versions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Introduced(String),
    Fixed(String),
    LastAffected(String),
}

pub struct Lists<'a> {
    folder: PathBuf,
    /// Never use the internet.
    offline: bool,
    log: &'a WriteLog<'a>,
    tell: &'a dyn Fn(&str),
    open: HashMap<String, Result<Connection, String>>,
    attacked: Option<Result<HashSet<String>, String>>,
    /// Lists that could not be used. A scan with trouble is not complete.
    pub trouble: Vec<String>,
}

/// The folder for the lists. All your projects share it.
pub fn usual_folder() -> Option<PathBuf> {
    if let Some(folder) = std::env::var_os("FERROBREACH_LISTS") {
        return Some(folder.into());
    }
    if let Some(cache) = std::env::var_os("XDG_CACHE_HOME").filter(|c| !c.is_empty()) {
        return Some(Path::new(&cache).join("ferrobreach"));
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let cache = if cfg!(target_os = "macos") {
        "Library/Caches"
    } else {
        ".cache"
    };
    Some(home.join(cache).join("ferrobreach"))
}

impl<'a> Lists<'a> {
    pub fn new(
        folder: PathBuf,
        offline: bool,
        log: &'a WriteLog<'a>,
        tell: &'a dyn Fn(&str),
    ) -> Lists<'a> {
        Lists {
            folder,
            offline,
            log,
            tell,
            open: HashMap::new(),
            attacked: None,
            trouble: Vec::new(),
        }
    }

    /// Everything that is known about one package, in any version.
    pub fn about(&mut self, world: &World, name: &str) -> Result<Vec<Advisory>, String> {
        let list = world.list();
        if !self.open.contains_key(&list) {
            let opened = self.fetch(&list);
            if let Err(why) = &opened {
                self.trouble.push(why.clone());
            }
            self.open.insert(list.clone(), opened);
        }
        let db = match &self.open[&list] {
            Ok(db) => db,
            Err(why) => return Err(why.clone()),
        };
        let ask = || -> rusqlite::Result<Vec<String>> {
            let mut question =
                db.prepare_cached("SELECT text FROM advisory WHERE name = ?1 AND world = ?2")?;
            let rows = question.query_map([name, &world.name()], |row| row.get(0))?;
            rows.collect()
        };
        // A new version of a Linux system can be missing. Without this, all its
        // packages would look fine.
        let knows = || -> rusqlite::Result<bool> {
            db.prepare_cached("SELECT 1 FROM world WHERE name = ?1")?
                .exists([world.name()])
        };
        if world.is_system()
            && !knows().map_err(|e| format!("the list of {list} is broken: {e}"))?
        {
            return Err(format!("the list does not know {} yet", world.name()));
        }
        let rows = ask().map_err(|e| format!("the list of {list} is broken: {e}"))?;
        rows.iter()
            .map(|text| serde_json::from_str(text).map_err(|e| e.to_string()))
            .collect()
    }

    /// The CVE numbers that are used in real attacks.
    pub fn attacked(&mut self) -> Result<&HashSet<String>, String> {
        if self.attacked.is_none() {
            let list = self.fetch_attacked();
            if let Err(why) = &list {
                self.trouble.push(why.clone());
            }
            self.attacked = Some(list);
        }
        match &self.attacked {
            Some(Ok(list)) => Ok(list),
            Some(Err(why)) => Err(why.clone()),
            None => Err("no list".to_string()),
        }
    }

    fn fetch(&self, list: &str) -> Result<Connection, String> {
        let file = file_of(&self.folder, list);
        self.renew(
            &file,
            &format!("list of known weaknesses in {list}"),
            |new| {
                let address = format!("{OSV}/{}/all.zip", list.replace(':', "%3A"));
                let mut zip = self.download(&address)?;
                (self.tell)(&format!("{list}: sorting the list"));
                build(&mut zip, new).map(|_| ())
            },
        )?;
        Connection::open_with_flags(&file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| e.to_string())
    }

    fn fetch_attacked(&self) -> Result<HashSet<String>, String> {
        let file = self.folder.join("attacked.json");
        self.renew(&file, "CISA list of attacked weaknesses", |new| {
            let mut from = self.download(ATTACKED)?;
            let mut text = String::new();
            from.read_to_string(&mut text).map_err(|e| e.to_string())?;
            is_alive(read_attacked(&text)?.date)?;
            std::fs::write(new, text).map_err(|e| e.to_string())
        })?;
        let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        let list = read_attacked(&text)?.vulnerabilities;
        Ok(list.into_iter().map(|one| one.cve).collect())
    }

    /// Make sure that the file is there and not too old.
    fn renew(
        &self,
        file: &Path,
        what: &str,
        make: impl FnOnce(&Path) -> Result<(), String>,
    ) -> Result<(), String> {
        let age = file
            .metadata()
            .and_then(|about| about.modified())
            .map(|time| SystemTime::now().duration_since(time).unwrap_or_default())
            .ok();
        if age.is_some_and(|age| age < FRESH) {
            return Ok(());
        }
        let done = if self.offline {
            Err("you chose --offline".to_string())
        } else {
            self.replace(file, make)
        };
        let Err(why) = done else { return Ok(()) };
        match age {
            Some(age) if age < USABLE => {
                let days = age.as_secs() / (24 * 60 * 60);
                (self.tell)(&format!("the {what} is {days} days old ({why})"));
                Ok(())
            }
            Some(_) => Err(format!("the {what} is older than 7 days ({why})")),
            None => Err(format!("I don't have the {what} ({why})")),
        }
    }

    /// Build the new file next to the old one, and change them in one step.
    fn replace(
        &self,
        file: &Path,
        make: impl FnOnce(&Path) -> Result<(), String>,
    ) -> Result<(), String> {
        std::fs::create_dir_all(&self.folder).map_err(|e| e.to_string())?;
        let new = tempfile::NamedTempFile::new_in(&self.folder).map_err(|e| e.to_string())?;
        make(new.path())?;
        new.persist(file).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn download(&self, address: &str) -> Result<std::fs::File, String> {
        (self.log)("download", address)?;
        (self.tell)(&format!("downloading {address}"));
        // A second call is harmless, so the answer does not matter.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        runtime.block_on(async {
            let plain = |e: reqwest::Error| {
                let why = e.without_url().to_string();
                format!("the download failed: {why}")
            };
            let client = reqwest::Client::builder()
                .user_agent(concat!("Ferrobreach/", env!("CARGO_PKG_VERSION")))
                .https_only(true)
                .connect_timeout(Duration::from_secs(15))
                .read_timeout(Duration::from_secs(60))
                .build()
                .map_err(plain)?;
            let answer = client.get(address).send().await.map_err(plain)?;
            let mut answer = answer.error_for_status().map_err(plain)?;
            let changed = answer.headers().get(reqwest::header::LAST_MODIFIED);
            if let Some(changed) = changed.and_then(|c| c.to_str().ok()) {
                is_alive(
                    jiff::fmt::rfc2822::parse(changed)
                        .ok()
                        .map(|z| z.timestamp()),
                )?;
            }
            let mut file = tempfile::tempfile_in(&self.folder).map_err(|e| e.to_string())?;
            let mut size = 0;
            while let Some(part) = answer.chunk().await.map_err(plain)? {
                size += part.len() as u64;
                if size > MOST_DOWNLOAD {
                    return Err("the download is too big".to_string());
                }
                file.write_all(&part).map_err(|e| e.to_string())?;
            }
            std::io::Seek::rewind(&mut file).map_err(|e| e.to_string())?;
            Ok(file)
        })
    }
}

/// Where a prepared list lies.
pub fn file_of(folder: &Path, list: &str) -> PathBuf {
    folder.join(format!("{}-{TABLES}.db", safe_name(list)))
}

fn safe_name(list: &str) -> String {
    let fine = |c: char| c.is_ascii_alphanumeric() || c == '.';
    list.chars()
        .map(|c| if fine(c) { c } else { '-' })
        .collect()
}

/// Did its makers change this list in the last weeks?
fn is_alive(changed: Option<jiff::Timestamp>) -> Result<(), String> {
    let changed = changed.ok_or("the date of the list is unclear")?;
    let age = jiff::Timestamp::now().duration_since(changed);
    if age.unsigned_abs() > FORGOTTEN {
        let day = changed.strftime("%-d %B %Y");
        return Err(format!("its makers have not updated it since {day}"));
    }
    Ok(())
}

#[derive(Deserialize)]
struct Attacked {
    #[serde(rename = "dateReleased")]
    date: Option<jiff::Timestamp>,
    vulnerabilities: Vec<AttackedOne>,
}

#[derive(Deserialize)]
struct AttackedOne {
    #[serde(rename = "cveID")]
    cve: String,
}

fn read_attacked(text: &str) -> Result<Attacked, String> {
    serde_json::from_str(text).map_err(|e| format!("the list is broken: {e}"))
}

/// The parts of an OSV entry that we need.
/// See <https://ossf.github.io/osv-schema/>.
#[derive(Deserialize)]
struct Entry {
    id: String,
    withdrawn: Option<String>,
    #[serde(default)]
    aliases: Vec<String>,
    /// Linux distributions write the CVE number here.
    #[serde(default)]
    upstream: Vec<String>,
    #[serde(default)]
    related: Vec<String>,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    severity: Vec<Score>,
    #[serde(default)]
    affected: Vec<Affected>,
    #[serde(default)]
    database_specific: serde_json::Value,
}

#[derive(Deserialize)]
struct Score {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    score: String,
}

#[derive(Deserialize)]
struct Affected {
    package: Option<Named>,
    #[serde(default)]
    ranges: Vec<Range>,
    #[serde(default)]
    versions: Vec<String>,
    #[serde(default)]
    severity: Vec<Score>,
    #[serde(default)]
    ecosystem_specific: serde_json::Value,
}

#[derive(Deserialize)]
struct Named {
    name: String,
    ecosystem: String,
}

#[derive(Deserialize)]
struct Range {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    events: Vec<HashMap<String, String>>,
}

/// Turn the zip file into a small database. Gives back the number of entries.
pub fn build(zip: &mut (impl Read + std::io::Seek), file: &Path) -> Result<usize, String> {
    let text = |e: &dyn std::fmt::Display| format!("the list is broken: {e}");
    let mut zip = zip::ZipArchive::new(zip).map_err(|e| text(&e))?;
    let mut db = Connection::open(file).map_err(|e| text(&e))?;
    db.execute_batch(
        "PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF;
         CREATE TABLE advisory (name TEXT NOT NULL, world TEXT NOT NULL, text TEXT NOT NULL);
         CREATE TABLE world (name TEXT PRIMARY KEY);",
    )
    .map_err(|e| text(&e))?;
    let all = db.transaction().map_err(|e| text(&e))?;
    let mut count = 0;
    {
        let mut insert = all
            .prepare("INSERT INTO advisory VALUES (?1, ?2, ?3)")
            .map_err(|e| text(&e))?;
        for i in 0..zip.len() {
            let entry = zip.by_index(i).map_err(|e| text(&e))?;
            if !entry.name().map_err(|e| text(&e))?.ends_with(".json") {
                continue;
            }
            let mut bytes = Vec::new();
            entry
                .take(MOST_ENTRY)
                .read_to_end(&mut bytes)
                .map_err(|e| text(&e))?;
            let entry: Entry = serde_json::from_slice(&bytes).map_err(|e| text(&e))?;
            for (name, world, advisory) in split(entry) {
                let json = serde_json::to_string(&advisory).map_err(|e| text(&e))?;
                insert
                    .execute(params![name, world, json])
                    .map_err(|e| text(&e))?;
                count += 1;
            }
        }
    }
    for finish in [
        "CREATE INDEX by_name ON advisory (name, world)",
        "INSERT INTO world SELECT DISTINCT world FROM advisory",
    ] {
        all.execute(finish, []).map_err(|e| text(&e))?;
    }
    all.commit().map_err(|e| text(&e))?;
    if count == 0 {
        // An empty list would make every package look fine.
        return Err("the list is empty".to_string());
    }
    Ok(count)
}

/// A container uses the kernel of the computer that it runs on.
pub fn is_kernel(package: &str) -> bool {
    package == "linux" || package.starts_with("linux-")
}

/// One row for each package of an entry.
fn split(entry: Entry) -> Vec<(String, String, Advisory)> {
    if entry.withdrawn.is_some() {
        return Vec::new();
    }
    let mut aliases = entry.aliases;
    aliases.extend(entry.upstream);
    // Older Ubuntu entries have the CVE number only here.
    if let Some(cve) = entry.id.strip_prefix("UBUNTU-")
        && entry.related.iter().any(|r| r == cve)
    {
        aliases.push(cve.to_string());
    }
    let mut rows = Vec::new();
    for affected in entry.affected {
        let Some(package) = affected.package else {
            continue;
        };
        // Debian's word for "this is no security problem".
        if affected.ecosystem_specific["urgency"] == "unimportant" {
            continue;
        }
        let system = ["Debian", "Ubuntu", "Alpine"]
            .iter()
            .any(|s| package.ecosystem.starts_with(s));
        // "Maven:https://..." is a Maven package from another address.
        let world = match package.ecosystem.split_once(':') {
            Some((first, _)) if !system => first.to_string(),
            _ => package.ecosystem,
        };
        // Lists that nobody asks for make the file very big: the paid and special
        // editions of Ubuntu, and Linux kernels. An image has no kernel of its own.
        let special = world.starts_with("Ubuntu:Pro") || world.starts_with("Ubuntu:Nvidia");
        if special || system && is_kernel(&package.name) {
            continue;
        }
        let ranges: Vec<Vec<Event>> = affected
            .ranges
            .iter()
            .filter(|r| r.kind != "GIT")
            .map(|r| r.events.iter().flat_map(event).collect())
            .collect();
        let versions = if system && !ranges.is_empty() {
            Vec::new()
        } else {
            affected.versions
        };
        let scores = [&affected.severity, &entry.severity];
        let rank = if entry.id.starts_with("MAL-") {
            Rank::Harmful
        } else {
            rank(&entry.database_specific["severity"], &scores)
        };
        let advisory = Advisory {
            id: entry.id.clone(),
            aliases: aliases.clone(),
            summary: entry.summary.chars().take(200).collect(),
            rank,
            ranges,
            versions,
        };
        rows.push((tidy(&world, &package.name), world, advisory));
    }
    rows
}

fn event(event: &HashMap<String, String>) -> Option<Event> {
    if let Some(version) = event.get("introduced") {
        return Some(Event::Introduced(version.clone()));
    }
    if let Some(version) = event.get("fixed") {
        return Some(Event::Fixed(version.clone()));
    }
    let last = event.get("last_affected")?;
    Some(Event::LastAffected(last.clone()))
}

fn rank(word: &serde_json::Value, scores: &[&Vec<Score>]) -> Rank {
    match word.as_str().map(str::to_uppercase).as_deref() {
        Some("LOW") => return Rank::Low,
        Some("MODERATE" | "MEDIUM") => return Rank::Medium,
        Some("HIGH") => return Rank::High,
        Some("CRITICAL") => return Rank::Critical,
        _ => {}
    }
    let all = scores.iter().flat_map(|list| list.iter());
    let score = all
        .filter(|s| s.kind == "CVSS_V3")
        .find_map(|s| cvss3(&s.score));
    match score {
        None => Rank::Unknown,
        Some(score) if score >= 9.0 => Rank::Critical,
        Some(score) if score >= 7.0 => Rank::High,
        Some(score) if score >= 4.0 => Rank::Medium,
        Some(_) => Rank::Low,
    }
}

/// The base score from a CVSS 3 text, such as `CVSS:3.1/AV:N/AC:L/...`.
/// See <https://www.first.org/cvss/v3.1/specification-document>, part 7.
fn cvss3(text: &str) -> Option<f64> {
    let parts: HashMap<&str, &str> = text.split('/').filter_map(|p| p.split_once(':')).collect();
    let pick = |name: &str, list: &[(&str, f64)]| {
        let value = parts.get(name)?;
        list.iter().find(|(word, _)| word == value).map(|(_, n)| *n)
    };
    let changed = *parts.get("S")? == "C";
    let place = pick("AV", &[("N", 0.85), ("A", 0.62), ("L", 0.55), ("P", 0.2)])?;
    let hard = pick("AC", &[("L", 0.77), ("H", 0.44)])?;
    let rights = if changed {
        pick("PR", &[("N", 0.85), ("L", 0.68), ("H", 0.5)])?
    } else {
        pick("PR", &[("N", 0.85), ("L", 0.62), ("H", 0.27)])?
    };
    let person = pick("UI", &[("N", 0.85), ("R", 0.62)])?;
    let harm = |name| pick(name, &[("H", 0.56), ("L", 0.22), ("N", 0.0)]);
    let all = 1.0 - (1.0 - harm("C")?) * (1.0 - harm("I")?) * (1.0 - harm("A")?);
    let impact = if changed {
        7.52 * (all - 0.029) - 3.25 * (all - 0.02).powi(15)
    } else {
        6.42 * all
    };
    if impact <= 0.0 {
        return Some(0.0);
    }
    let ease = 8.22 * place * hard * rights * person;
    let total = if changed {
        1.08 * (impact + ease)
    } else {
        impact + ease
    };
    // Always rounded up to one digit, as the document says.
    Some((total.min(10.0) * 10.0 - 1e-6).ceil() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_follow_the_official_examples() {
        for (text, score) in [
            ("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", 9.8),
            ("CVSS:3.1/AV:N/AC:L/PR:N/UI:R/S:C/C:L/I:L/A:N", 6.1),
            ("CVSS:3.0/AV:N/AC:L/PR:N/UI:N/S:C/C:H/I:H/A:H", 10.0),
            ("CVSS:3.1/AV:L/AC:L/PR:L/UI:N/S:U/C:H/I:H/A:H", 7.8),
            ("CVSS:3.1/AV:N/AC:H/PR:N/UI:N/S:U/C:H/I:N/A:N", 5.9),
            ("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:N", 0.0),
        ] {
            assert_eq!(cvss3(text), Some(score), "{text}");
        }
        assert_eq!(cvss3("CVSS:4.0/AV:N"), None);
    }

    #[test]
    fn an_empty_or_broken_list_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        let mut empty = std::io::Cursor::new(Vec::new());
        zip::ZipWriter::new(&mut empty).finish().unwrap();
        assert!(build(&mut empty, &folder.path().join("a")).is_err());
        let mut broken = std::io::Cursor::new(b"no zip".to_vec());
        assert!(build(&mut broken, &folder.path().join("b")).is_err());
        assert!(read_attacked("{}").is_err());
        let day = |text: &str| text.parse::<jiff::Timestamp>().ok();
        assert!(is_alive(Some(jiff::Timestamp::now())).is_ok());
        assert!(is_alive(day("2024-10-04T15:53:24Z")).is_err());
        assert!(is_alive(None).is_err());
    }

    #[test]
    fn without_a_list_nothing_is_fine() {
        let folder = tempfile::tempdir().unwrap();
        let log = |_: &str, _: &str| Ok(());
        let mut lists = Lists::new(folder.path().to_path_buf(), true, &log, &|_| {});
        assert!(lists.about(&World::Npm, "a").is_err());
        assert!(lists.attacked().is_err());
        assert_eq!(lists.trouble.len(), 2);
    }
}
