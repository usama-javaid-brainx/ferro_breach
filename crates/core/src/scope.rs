//! The scope gate: nothing is tested without a ticket.
//!
//! `scope.toml` is your written permission in a form a program can read. This
//! module is the only place that can print a ticket ([`AllowedHost`] or
//! [`AllowedAccount`]), and later every check will ask for one.
//!
//! Outside this module a ticket cannot be made by hand. This does not compile:
//!
//! ```compile_fail,E0451
//! use ferrobreach_core::scope::{AllowedHost, Level};
//! let cheat = AllowedHost { name: "example.com".to_string(), level: Level::Look, ports: None };
//! ```

use std::fmt;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use serde::Deserialize;

use crate::secret::safe_target;

/// How far a test may go. Each level also allows the levels before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Only look: normal requests and read-only AWS calls.
    #[default]
    Look,
    /// Also send test attacks that stop at proof (from App M6).
    Active,
    /// Also change settings, one at a time, after a yes (from AWS M5).
    Fix,
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Level::Look => "look",
            Level::Active => "active",
            Level::Fix => "fix",
        })
    }
}

/// Everything that can make the gate say no.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum Refused {
    #[error("I can't read {file}: {why}")]
    Unreadable { file: String, why: String },
    #[error("{0}")]
    BadScope(String),
    #[error("permission ended on {0}")]
    Ended(Date),
    #[error("{0} is not in your scope file, so I will not test it")]
    NotListed(String),
    #[error("{name} allows level \"{allowed}\", but this needs \"{wanted}\"")]
    LevelTooHigh {
        name: String,
        allowed: Level,
        wanted: Level,
    },
}

/// The whole `scope.toml` file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// Who gave the permission.
    owner: String,
    /// The last day that testing is allowed.
    expires: Date,
    #[serde(default, rename = "target")]
    targets: Vec<Target>,
}

/// One thing you may test: an app, its hosts and its AWS accounts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    name: String,
    #[serde(default)]
    level: Level,
    #[serde(default)]
    hosts: Vec<String>,
    /// Only these ports may be tested. Without this line, every port may.
    #[serde(default)]
    ports: Option<Vec<u16>>,
    #[serde(default)]
    aws_accounts: Vec<String>,
    /// Folders with your code. A relative folder starts at the scope file.
    #[serde(default)]
    code: Vec<PathBuf>,
    /// Parts of the code folders that are left out, such as practice files.
    #[serde(default)]
    skip_code: Vec<String>,
    /// Docker images on this computer, such as `my-shop:latest`.
    #[serde(default)]
    images: Vec<String>,
}

/// Proof that a host passed the gate. The fields are private on purpose.
#[derive(Debug, Clone, PartialEq)]
pub struct AllowedHost {
    name: String,
    level: Level,
    ports: Option<Vec<u16>>,
}

impl AllowedHost {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The only ports that may be tested, if the scope file names them.
    pub fn ports(&self) -> Option<&[u16]> {
        self.ports.as_deref()
    }

    pub fn allows_port(&self, port: u16) -> bool {
        self.ports.as_ref().is_none_or(|list| list.contains(&port))
    }

    /// The same ticket for fewer ports. It can only become smaller.
    pub fn only_ports(mut self, wanted: &[u16]) -> AllowedHost {
        let kept = wanted
            .iter()
            .copied()
            .filter(|port| self.allows_port(*port))
            .collect();
        self.ports = Some(kept);
        self
    }

    pub fn level(&self) -> Level {
        self.level
    }
}

/// Proof that an AWS account passed the gate.
#[derive(Debug, Clone, PartialEq)]
pub struct AllowedAccount {
    number: String,
    level: Level,
}

impl AllowedAccount {
    pub fn number(&self) -> &str {
        &self.number
    }

    pub fn level(&self) -> Level {
        self.level
    }
}

/// Proof that a code folder passed the gate. Nothing outside it may be read.
#[derive(Debug, Clone, PartialEq)]
pub struct AllowedFolder {
    path: PathBuf,
    skipped: Vec<String>,
}

impl AllowedFolder {
    /// The real folder, without links.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Parts that the owner left out. The results must say so.
    pub fn skipped(&self) -> &[String] {
        &self.skipped
    }

    /// The last part of the path. Every result begins with it.
    pub fn name(&self) -> String {
        folder_name(&self.path)
    }
}

/// Proof that a Docker image passed the gate.
#[derive(Debug, Clone, PartialEq)]
pub struct AllowedImage {
    name: String,
}

impl AllowedImage {
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// All tickets for one target.
#[derive(Debug, PartialEq)]
pub struct Tickets {
    /// The name of the target, also when somebody asked for one of its hosts.
    pub target: String,
    pub hosts: Vec<AllowedHost>,
    pub accounts: Vec<AllowedAccount>,
    pub folders: Vec<AllowedFolder>,
    pub images: Vec<AllowedImage>,
}

impl Tickets {
    fn empty(target: &Target) -> Tickets {
        Tickets {
            target: target.name.clone(),
            hosts: vec![],
            accounts: vec![],
            folders: vec![],
            images: vec![],
        }
    }
}

impl Scope {
    pub fn load(path: &Path) -> Result<Scope, Refused> {
        let text = std::fs::read_to_string(path).map_err(|e| Refused::Unreadable {
            file: path.display().to_string(),
            why: e.to_string(),
        })?;
        let mut scope = Scope::parse(&text)?;
        let here = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        scope.find_folders(here.parent().unwrap_or(Path::new(".")))?;
        Ok(scope)
    }

    /// Turn every code folder into its real path, without `..` and links.
    fn find_folders(&mut self, start: &Path) -> Result<(), Refused> {
        let mut names = Vec::new();
        for target in &mut self.targets {
            for folder in &mut target.code {
                let asked = folder.display().to_string();
                let bad = |why: &str| Err(Refused::BadScope(format!("code folder {asked}: {why}")));
                *folder = match start.join(&*folder).canonicalize() {
                    Ok(real) if real.is_dir() => real,
                    Ok(_) => return bad("this is a file, not a folder"),
                    Err(_) => return bad("I can't find it"),
                };
                if folder.parent().is_none() {
                    return bad("this is your whole computer. Name one project");
                }
                let name = (target.name.clone(), folder_name(folder));
                if names.contains(&name) {
                    return bad("two folders of one target have the same name");
                }
                names.push(name);
            }
        }
        Ok(())
    }

    pub fn parse(text: &str) -> Result<Scope, Refused> {
        let scope: Scope = toml::from_str(text)
            .map_err(|e| Refused::BadScope(format!("mistake in the scope file: {e}")))?;
        scope.check_for_mistakes()?;
        Ok(scope)
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn expires(&self) -> Date {
        self.expires
    }

    /// Tickets for a target, by its name in the scope file.
    ///
    /// A single host or account number from the file works too.
    pub fn allow(&self, asked: &str, wanted: Level, today: Date) -> Result<Tickets, Refused> {
        if permission_has_ended(self.expires, today) {
            return Err(Refused::Ended(self.expires));
        }
        if let Some(target) = self.targets.iter().find(|t| t.name == asked) {
            target.check_level(wanted)?;
            return Ok(Tickets {
                hosts: target
                    .hosts
                    .iter()
                    .map(|h| target.host_ticket(h, wanted))
                    .collect(),
                accounts: target
                    .aws_accounts
                    .iter()
                    .map(|a| account_ticket(a, wanted))
                    .collect(),
                folders: target
                    .code
                    .iter()
                    .map(|path| AllowedFolder {
                        path: path.clone(),
                        skipped: target.skip_code.clone(),
                    })
                    .collect(),
                images: target
                    .images
                    .iter()
                    .map(|name| AllowedImage { name: name.clone() })
                    .collect(),
                ..Tickets::empty(target)
            });
        }
        let host = tidy_host(asked);
        for target in &self.targets {
            if target.hosts.iter().any(|h| tidy_host(h) == host) {
                target.check_level(wanted)?;
                return Ok(Tickets {
                    hosts: vec![target.host_ticket(&host, wanted)],
                    ..Tickets::empty(target)
                });
            }
            if target.aws_accounts.iter().any(|a| a == asked) {
                target.check_level(wanted)?;
                return Ok(Tickets {
                    accounts: vec![account_ticket(asked, wanted)],
                    ..Tickets::empty(target)
                });
            }
        }
        Err(Refused::NotListed(safe_target(asked)))
    }

    /// Stop early on mistakes that could widen the scope by accident.
    fn check_for_mistakes(&self) -> Result<(), Refused> {
        let bad = |text: String| Err(Refused::BadScope(text));
        let mut names: Vec<&str> = Vec::new();
        let mut places: Vec<String> = Vec::new();
        for target in &self.targets {
            if target.name.trim().is_empty() {
                return bad("every target needs a name".to_string());
            }
            names.push(&target.name);
            if target.hosts.is_empty()
                && target.aws_accounts.is_empty()
                && target.code.is_empty()
                && target.images.is_empty()
            {
                return bad(format!(
                    "{} has no hosts, no code, no images and no AWS accounts",
                    target.name
                ));
            }
            for part in &target.skip_code {
                let odd = part.starts_with(['/', '.', '*']) || part.ends_with('/');
                if part.is_empty() || (odd && !part.starts_with(".github")) {
                    return bad(format!(
                        "skip_code \"{part}\": write a path inside the code folder, such as \
                         tests/samples"
                    ));
                }
            }
            for image in &target.images {
                if !is_image_name(image) {
                    return bad(format!(
                        "\"{image}\" is not the name of a Docker image. Write a name such \
                         as my-shop:latest"
                    ));
                }
            }
            for host in &target.hosts {
                if !is_plain_host(host) {
                    return bad(format!(
                        "\"{host}\" is not one plain host. Write a name such as \
                         example.com, without https://, a path, a port or *"
                    ));
                }
                places.push(tidy_host(host));
            }
            if target
                .ports
                .as_ref()
                .is_some_and(|p| p.is_empty() || p.contains(&0))
            {
                return bad(format!(
                    "{}: write at least one real port, or delete the ports line",
                    target.name
                ));
            }
            for account in &target.aws_accounts {
                if account.len() != 12 || !account.chars().all(|c| c.is_ascii_digit()) {
                    return bad(format!("AWS account \"{account}\" must have 12 digits"));
                }
                places.push(account.clone());
            }
        }
        // The same place twice could carry two different levels.
        for (position, place) in places.iter().enumerate() {
            if places[..position].contains(place) {
                return bad(format!("{place} is in the scope file twice"));
            }
        }
        for (position, name) in names.iter().enumerate() {
            if names[..position].contains(name) || places.iter().any(|p| p == name) {
                return bad(format!("the name {name} is used twice"));
            }
        }
        Ok(())
    }
}

impl Target {
    fn host_ticket(&self, host: &str, level: Level) -> AllowedHost {
        AllowedHost {
            name: tidy_host(host),
            level,
            ports: self.ports.clone(),
        }
    }

    fn check_level(&self, wanted: Level) -> Result<(), Refused> {
        if wanted > self.level {
            return Err(Refused::LevelTooHigh {
                name: self.name.clone(),
                allowed: self.level,
                wanted,
            });
        }
        Ok(())
    }
}

/// Is the permission over? The last day itself is still allowed.
fn permission_has_ended(last_day: Date, today: Date) -> bool {
    today > last_day
}

/// One standard way to write a host: no spaces around it, no dot at the end,
/// and small letters. So ` Example.com. ` and `example.com` are the same host.
///
/// Only one dot goes. `example.com..` is a mistake, and it stays visible.
fn tidy_host(host: &str) -> String {
    let host = host.trim();
    host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase()
}

fn account_ticket(number: &str, level: Level) -> AllowedAccount {
    AllowedAccount {
        number: number.to_string(),
        level,
    }
}

/// True for one name or IP address. A whole network or a pattern is not one host.
fn is_plain_host(host: &str) -> bool {
    let host = host.trim();
    let is_name = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    is_name || host.parse::<std::net::Ipv6Addr>().is_ok()
}

/// True for `my-shop:latest`. It never begins with `-`, because Docker would
/// take that for an option.
fn is_image_name(name: &str) -> bool {
    let fine = |c: char| c.is_ascii_alphanumeric() || "._-/:@".contains(c);
    name.starts_with(|c: char| c.is_ascii_alphanumeric()) && name.chars().all(fine)
}

fn folder_name(path: &Path) -> String {
    let last = path.file_name().unwrap_or(path.as_os_str());
    last.to_string_lossy().into_owned()
}

/// Only the tests of this crate can use this shortcut. It is never shipped.
#[cfg(test)]
pub(crate) fn ticket_for_tests(host: &str) -> AllowedHost {
    AllowedHost {
        name: tidy_host(host),
        level: Level::Look,
        ports: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAB: &str = r#"
        owner = "Test person"
        expires = "2027-03-31"

        [[target]]
        name = "my-lab"
        hosts = ["localhost", "127.0.0.1"]
        aws_accounts = ["123456789012"]

        [[target]]
        name = "deep-lab"
        level = "active"
        hosts = ["deep.example"]
    "#;

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    fn ask(asked: &str, level: Level) -> Result<Tickets, Refused> {
        Scope::parse(LAB)
            .unwrap()
            .allow(asked, level, day("2027-01-01"))
    }

    #[test]
    fn listed_target_gets_tickets() {
        let tickets = ask("my-lab", Level::Look).unwrap();
        let names: Vec<_> = tickets.hosts.iter().map(AllowedHost::name).collect();
        assert_eq!(names, ["localhost", "127.0.0.1"]);
        assert_eq!(tickets.accounts[0].number(), "123456789012");
    }

    #[test]
    fn one_host_gets_only_its_own_ticket() {
        let tickets = ask("localhost", Level::Look).unwrap();
        assert_eq!(tickets.hosts.len(), 1);
        assert!(tickets.accounts.is_empty());
        let tickets = ask("123456789012", Level::Look).unwrap();
        assert!(tickets.hosts.is_empty());
    }

    #[test]
    fn unknown_host_is_not_listed() {
        for host in ["example.com", "localhost.example.com", "deep.example.com"] {
            let answer = ask(host, Level::Look);
            assert_eq!(answer, Err(Refused::NotListed(host.to_string())));
        }
    }

    #[test]
    fn level_is_respected() {
        assert!(matches!(
            ask("my-lab", Level::Active),
            Err(Refused::LevelTooHigh { .. })
        ));
        assert!(matches!(
            ask("localhost", Level::Active),
            Err(Refused::LevelTooHigh { .. })
        ));
        assert!(matches!(
            ask("deep-lab", Level::Fix),
            Err(Refused::LevelTooHigh { .. })
        ));
        // A ticket holds the level that was asked for, never more.
        let tickets = ask("deep-lab", Level::Look).unwrap();
        assert_eq!(tickets.hosts[0].level(), Level::Look);
        assert!(ask("deep-lab", Level::Active).is_ok());
    }

    #[test]
    fn messy_host_still_matches() {
        let tickets = ask(" LocalHost. ", Level::Look).unwrap();
        assert_eq!(tickets.hosts[0].name(), "localhost");
    }

    #[test]
    fn the_last_day_is_still_allowed() {
        let last_day = day("2027-03-31");
        assert!(!permission_has_ended(last_day, day("2027-01-01")));
        assert!(!permission_has_ended(last_day, last_day));
        assert!(permission_has_ended(last_day, day("2027-04-01")));
    }

    #[test]
    fn hosts_are_written_in_one_way() {
        assert_eq!(tidy_host("example.com"), "example.com");
        assert_eq!(tidy_host("  Example.COM "), "example.com");
        assert_eq!(tidy_host("example.com."), "example.com");
        assert_eq!(tidy_host("example.com.."), "example.com.");
        // This K is another letter that only looks like a K. It must not match.
        assert_ne!(tidy_host("\u{212a}ite.example"), "kite.example");
    }

    #[test]
    fn unknown_host_is_refused() {
        assert!(ask("example.com", Level::Look).is_err());
    }

    #[test]
    fn old_permission_is_refused() {
        let scope = Scope::parse(LAB).unwrap();
        let answer = scope.allow("my-lab", Level::Look, day("2027-04-01"));
        assert_eq!(answer, Err(Refused::Ended(day("2027-03-31"))));
    }

    #[test]
    fn look_only_is_the_default() {
        assert_eq!(Scope::parse(LAB).unwrap().targets[0].level, Level::Look);
    }

    fn with_target(lines: &str) -> Result<Scope, Refused> {
        Scope::parse(&format!(
            "owner = \"T\"\nexpires = \"2027-03-31\"\n[[target]]\n{lines}"
        ))
    }

    #[test]
    fn wide_or_unclear_hosts_are_refused() {
        for host in [
            "*",
            "*.example.com",
            "0.0.0.0/0",
            "https://example.com",
            "example.com/admin",
            "example.com:8080",
            "a.com,b.com",
            "",
        ] {
            let answer = with_target(&format!("name = \"x\"\nhosts = [\"{host}\"]"));
            assert!(answer.is_err(), "{host:?} should be refused");
        }
        assert!(with_target("name = \"x\"\nhosts = [\"::1\", \"a-b.example\"]").is_ok());
    }

    #[test]
    fn ports_can_only_become_fewer() {
        let scope = with_target("name = \"x\"\nhosts = [\"a.b\"]\nports = [80, 443]").unwrap();
        let tickets = scope.allow("x", Level::Look, day("2027-01-01")).unwrap();
        let ticket = tickets.hosts[0].clone();
        assert!(ticket.allows_port(443) && !ticket.allows_port(22));
        let smaller = ticket.only_ports(&[443, 22]);
        assert_eq!(smaller.ports(), Some(&[443][..]));
    }

    #[test]
    fn code_folders_become_real_paths() {
        let place = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(place.path().join("app/inside")).unwrap();
        std::fs::write(place.path().join("file"), "").unwrap();
        let load = |code: &str| {
            let file = place.path().join("scope.toml");
            let text = format!(
                "owner = \"T\"\nexpires = \"2027-03-31\"\n[[target]]\nname = \"x\"\ncode = {code}"
            );
            std::fs::write(&file, text).unwrap();
            Scope::load(&file)
        };
        let scope = load("[\"app/inside/..\"]").unwrap();
        let tickets = scope.allow("x", Level::Look, day("2027-01-01")).unwrap();
        assert_eq!(tickets.folders[0].name(), "app");
        assert!(tickets.folders[0].path().is_absolute());
        for bad in ["[\"none\"]", "[\"file\"]", "[\"/\"]", "[\"app\", \"app\"]"] {
            assert!(load(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn image_names_can_not_be_options() {
        assert!(with_target("name = \"x\"\nimages = [\"a.example/shop:1.2\"]").is_ok());
        for bad in ["-o/etc/x", "", "a b", "a;b"] {
            let answer = with_target(&format!("name = \"x\"\nimages = [\"{bad}\"]"));
            assert!(answer.is_err(), "{bad:?}");
        }
    }

    #[test]
    fn mistakes_in_the_file_are_refused() {
        // A typing mistake must not silently change what is allowed.
        assert!(with_target("name = \"x\"\nhosts = [\"a.b\"]\nlevl = \"look\"").is_err());
        assert!(with_target("name = \"x\"\nhosts = [\"a.b\"]\nlevel = \"attack\"").is_err());
        assert!(with_target("name = \"x\"").is_err());
        assert!(with_target("name = \"x\"\nhosts = [\"a.b\"]\nports = []").is_err());
        assert!(with_target("name = \"x\"\nhosts = [\"a.b\"]\nports = [70000]").is_err());
        assert!(with_target("name = \"x\"\naws_accounts = [\"123\"]").is_err());
        assert!(with_target("name = \"x\"\nhosts = [\"a.b\", \"a.b\"]").is_err());
        assert!(with_target("name = \"a.b\"\nhosts = [\"a.b\"]").is_err());
        assert!(Scope::parse("owner = \"T\"").is_err());
    }
}
