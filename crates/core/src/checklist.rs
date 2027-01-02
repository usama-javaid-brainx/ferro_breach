//! The list of all checks. The words live in `checks/`, one text file per check.

use std::collections::BTreeMap;

use serde::Deserialize;

/// How bad a problem is. The order matters: critical is the highest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn word(self) -> &'static str {
        match self {
            Severity::Low => "Low",
            Severity::Medium => "Medium",
            Severity::High => "High",
            Severity::Critical => "Critical",
        }
    }
}

/// One check, in plain English.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    #[serde(skip)]
    pub id: &'static str,
    pub title: String,
    pub group: String,
    pub severity: Severity,
    /// What an attacker can do with it.
    pub why: String,
    /// The short fix, in one or two sentences.
    pub fix: String,
    /// What may stop working after the fix.
    pub breaks: String,
    pub undo: String,
    /// How a person can see without this tool that it is repaired.
    pub test: String,
    /// Security words that this card uses, explained.
    #[serde(default)]
    pub words: BTreeMap<String, String>,
    /// The exact fix for each technology.
    pub how: Vec<HowTo>,
}

/// The exact fix for one technology, such as Nginx or Rails.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HowTo {
    pub with: String,
    #[serde(rename = "do")]
    pub step: String,
    pub code: Option<String>,
}

const FILES: &[(&str, &str)] = &[
    (
        "open-database",
        include_str!("../../../checks/open-database.toml"),
    ),
    (
        "redis-no-password",
        include_str!("../../../checks/redis-no-password.toml"),
    ),
    (
        "open-admin-port",
        include_str!("../../../checks/open-admin-port.toml"),
    ),
    ("no-https", include_str!("../../../checks/no-https.toml")),
    (
        "https-redirect",
        include_str!("../../../checks/https-redirect.toml"),
    ),
    (
        "certificate-bad",
        include_str!("../../../checks/certificate-bad.toml"),
    ),
    (
        "certificate-ends-soon",
        include_str!("../../../checks/certificate-ends-soon.toml"),
    ),
    ("old-tls", include_str!("../../../checks/old-tls.toml")),
    (
        "hsts-missing",
        include_str!("../../../checks/hsts-missing.toml"),
    ),
    (
        "csp-missing",
        include_str!("../../../checks/csp-missing.toml"),
    ),
    ("csp-weak", include_str!("../../../checks/csp-weak.toml")),
    ("framing", include_str!("../../../checks/framing.toml")),
    (
        "content-type-guess",
        include_str!("../../../checks/content-type-guess.toml"),
    ),
    (
        "version-shown",
        include_str!("../../../checks/version-shown.toml"),
    ),
    ("cors-open", include_str!("../../../checks/cors-open.toml")),
    (
        "cookie-secure",
        include_str!("../../../checks/cookie-secure.toml"),
    ),
    (
        "cookie-httponly",
        include_str!("../../../checks/cookie-httponly.toml"),
    ),
    (
        "cookie-samesite",
        include_str!("../../../checks/cookie-samesite.toml"),
    ),
    (
        "private-file",
        include_str!("../../../checks/private-file.toml"),
    ),
    (
        "folder-list",
        include_str!("../../../checks/folder-list.toml"),
    ),
    (
        "debug-page",
        include_str!("../../../checks/debug-page.toml"),
    ),
    (
        "secret-in-javascript",
        include_str!("../../../checks/secret-in-javascript.toml"),
    ),
    (
        "source-map",
        include_str!("../../../checks/source-map.toml"),
    ),
    (
        "dangling-name",
        include_str!("../../../checks/dangling-name.toml"),
    ),
    (
        "unlisted-subdomain",
        include_str!("../../../checks/unlisted-subdomain.toml"),
    ),
    (
        "spf-missing",
        include_str!("../../../checks/spf-missing.toml"),
    ),
    (
        "dmarc-weak",
        include_str!("../../../checks/dmarc-weak.toml"),
    ),
    (
        "secret-in-code",
        include_str!("../../../checks/secret-in-code.toml"),
    ),
    (
        "secret-in-history",
        include_str!("../../../checks/secret-in-history.toml"),
    ),
    (
        "package-harmful",
        include_str!("../../../checks/package-harmful.toml"),
    ),
    (
        "package-attacked",
        include_str!("../../../checks/package-attacked.toml"),
    ),
    (
        "package-serious",
        include_str!("../../../checks/package-serious.toml"),
    ),
    (
        "package-weak",
        include_str!("../../../checks/package-weak.toml"),
    ),
    (
        "docker-power",
        include_str!("../../../checks/docker-power.toml"),
    ),
    (
        "docker-open-database",
        include_str!("../../../checks/docker-open-database.toml"),
    ),
    (
        "docker-password",
        include_str!("../../../checks/docker-password.toml"),
    ),
    (
        "docker-download",
        include_str!("../../../checks/docker-download.toml"),
    ),
    (
        "docker-root",
        include_str!("../../../checks/docker-root.toml"),
    ),
    (
        "docker-copies-all",
        include_str!("../../../checks/docker-copies-all.toml"),
    ),
    (
        "docker-no-version",
        include_str!("../../../checks/docker-no-version.toml"),
    ),
    (
        "nginx-path-escape",
        include_str!("../../../checks/nginx-path-escape.toml"),
    ),
    (
        "nginx-header-lost",
        include_str!("../../../checks/nginx-header-lost.toml"),
    ),
    (
        "server-folder-list",
        include_str!("../../../checks/server-folder-list.toml"),
    ),
    (
        "server-old-tls",
        include_str!("../../../checks/server-old-tls.toml"),
    ),
    (
        "server-status-open",
        include_str!("../../../checks/server-status-open.toml"),
    ),
    (
        "workflow-stranger-code",
        include_str!("../../../checks/workflow-stranger-code.toml"),
    ),
    (
        "workflow-injection",
        include_str!("../../../checks/workflow-injection.toml"),
    ),
    (
        "workflow-rights",
        include_str!("../../../checks/workflow-rights.toml"),
    ),
    (
        "workflow-not-fixed",
        include_str!("../../../checks/workflow-not-fixed.toml"),
    ),
    (
        "secret-in-image",
        include_str!("../../../checks/secret-in-image.toml"),
    ),
    (
        "image-package",
        include_str!("../../../checks/image-package.toml"),
    ),
    (
        "image-package-weak",
        include_str!("../../../checks/image-package-weak.toml"),
    ),
    (
        "image-no-repair",
        include_str!("../../../checks/image-no-repair.toml"),
    ),
];

/// All checks, in the order in which people should read them.
#[derive(Debug)]
pub struct Checklist {
    checks: Vec<Check>,
}

/// Which checks should run.
#[derive(Debug, Default)]
pub struct Wish {
    /// Names of checks or groups. Empty means all of them.
    pub only: Vec<String>,
    pub skip: Vec<String>,
    /// Leave out everything below this.
    pub at_least: Option<Severity>,
}

#[derive(Debug, thiserror::Error)]
pub enum ChecklistError {
    #[error("the file of check {0} has a mistake: {1}")]
    Broken(&'static str, toml::de::Error),
    #[error("there is no check or group named {0}. See: ferrobreach checks")]
    Unknown(String),
    #[error("no check is left with these choices")]
    Empty,
}

impl Checklist {
    pub fn load() -> Result<Checklist, ChecklistError> {
        let mut checks = Vec::new();
        for (id, text) in FILES {
            let mut check: Check =
                toml::from_str(text).map_err(|e| ChecklistError::Broken(id, e))?;
            check.id = id;
            checks.push(check);
        }
        Ok(Checklist { checks })
    }

    pub fn all(&self) -> &[Check] {
        &self.checks
    }

    /// The checks of one part: `web` or `code`.
    pub fn of_part(&self, part: &str) -> impl Iterator<Item = &Check> {
        self.checks.iter().filter(move |c| c.part() == part)
    }

    pub fn find(&self, id: &str) -> Option<&Check> {
        self.checks.iter().find(|c| c.id == id)
    }

    /// The names of the checks that should run.
    ///
    /// An unknown name is an error. Ignoring it could hide that a check never ran.
    pub fn choose(&self, wish: &Wish) -> Result<Vec<&'static str>, ChecklistError> {
        for word in wish.only.iter().chain(&wish.skip) {
            if !self.checks.iter().any(|c| c.is_called(word)) {
                return Err(ChecklistError::Unknown(word.clone()));
            }
        }
        let chosen: Vec<&'static str> = self
            .checks
            .iter()
            .filter(|c| wish.only.is_empty() || wish.only.iter().any(|w| c.is_called(w)))
            .filter(|c| !wish.skip.iter().any(|w| c.is_called(w)))
            .filter(|c| wish.at_least.is_none_or(|lowest| c.severity >= lowest))
            .map(|c| c.id)
            .collect();
        if chosen.is_empty() {
            return Err(ChecklistError::Empty);
        }
        Ok(chosen)
    }
}

impl Check {
    /// `web` looks from outside, and `code` reads your files and images.
    pub fn part(&self) -> &'static str {
        match self.group.as_str() {
            "secrets" | "packages" | "docker" | "server" | "workflows" | "image" => "code",
            _ => "web",
        }
    }

    fn is_called(&self, word: &str) -> bool {
        self.id == word || self.group == word || self.part() == word
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn every_check_explains_itself_and_has_a_fix() {
        let list = Checklist::load().unwrap();
        for check in list.all() {
            assert!(check.title.len() > 10, "{} needs a title", check.id);
            assert!(check.why.len() > 20, "{} needs a reason", check.id);
            assert!(check.fix.len() > 20, "{} needs a fix", check.id);
            for text in [&check.breaks, &check.undo, &check.test] {
                assert!(!text.trim().is_empty(), "{} is not complete", check.id);
            }
            assert!(!check.how.is_empty(), "{} needs an exact fix", check.id);
        }
    }

    #[test]
    fn every_file_in_the_folder_is_used() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../checks");
        let mut files: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        let mut used: Vec<String> = FILES.iter().map(|(id, _)| format!("{id}.toml")).collect();
        used.sort();
        assert_eq!(files, used);
    }

    #[test]
    fn checks_can_be_chosen() {
        let list = Checklist::load().unwrap();
        let wish = Wish {
            only: words(&["cookies", "private-file"]),
            skip: words(&["cookie-samesite"]),
            at_least: None,
        };
        let chosen = list.choose(&wish).unwrap();
        assert_eq!(chosen, ["cookie-secure", "cookie-httponly", "private-file"]);

        let wish = Wish {
            at_least: Some(Severity::Critical),
            ..Wish::default()
        };
        assert!(list.choose(&wish).unwrap().contains(&"redis-no-password"));
        assert!(!list.choose(&wish).unwrap().contains(&"framing"));
        assert_eq!(
            list.choose(&Wish::default()).unwrap().len(),
            list.all().len()
        );
    }

    #[test]
    fn a_wrong_choice_is_an_error() {
        let list = Checklist::load().unwrap();
        let wish = Wish {
            skip: words(&["cokies"]),
            ..Wish::default()
        };
        assert!(matches!(
            list.choose(&wish),
            Err(ChecklistError::Unknown(_))
        ));
        let wish = Wish {
            only: words(&["dns"]),
            skip: words(&["dns"]),
            at_least: None,
        };
        assert!(matches!(list.choose(&wish), Err(ChecklistError::Empty)));
    }
}
