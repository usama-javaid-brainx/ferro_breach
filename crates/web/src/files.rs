//! Files and pages that should never be public.

use ferrobreach_core::results::{Certainty, Results};
use regex::Regex;

use crate::Site;
use crate::visit::{Answer, Ask, NoAnswer, Visitor};

/// How to recognise the real file.
///
/// Many sites answer every address with "200 OK" and a friendly page. So the
/// status alone proves nothing, and we look at the first bytes.
enum Sign {
    Starts(&'static [u8]),
    Contains(&'static str),
    /// Lines like `NAME=value`, and not a web page.
    Settings,
    GitHead,
}

const PRIVATE: &[(&str, Sign)] = &[
    ("/.env", Sign::Settings),
    ("/.env.local", Sign::Settings),
    ("/.env.production", Sign::Settings),
    ("/.env.backup", Sign::Settings),
    ("/.git/HEAD", Sign::GitHead),
    ("/.aws/credentials", Sign::Contains("aws_access_key_id")),
    ("/.DS_Store", Sign::Starts(b"\0\0\0\x01Bud1")),
    ("/backup.zip", Sign::Starts(b"PK\x03\x04")),
    ("/backup.tar.gz", Sign::Starts(b"\x1f\x8b")),
    ("/backup.sql", Sign::Contains("INSERT INTO")),
    ("/dump.sql", Sign::Contains("INSERT INTO")),
    ("/database.sql", Sign::Contains("INSERT INTO")),
    ("/wp-config.php.bak", Sign::Contains("DB_PASSWORD")),
    ("/config/master.key", Sign::GitHead),
    ("/storage/logs/laravel.log", Sign::Contains("local.ERROR")),
    ("/server-status", Sign::Contains("Apache Server Status")),
];

const DEBUG: &[(&str, &str)] = &[
    ("/phpinfo.php", "<title>PHP"),
    ("/actuator/env", "\"propertySources\""),
    ("/_profiler/", "Symfony Profiler"),
    ("/telescope/requests", "<title>Telescope"),
    ("/rails/info/properties", "Rails version"),
];

const FOLDERS: [&str; 6] = [
    "/backup/",
    "/uploads/",
    "/files/",
    "/static/",
    "/assets/",
    "/images/",
];

/// An address that no site has. Debug mode shows itself on the error page.
const NOWHERE: &str = "/ferrobreach-this-page-does-not-exist";
const DEBUG_SIGNS: [(&str, &str); 4] = [
    ("DEBUG = True", "Django"),
    ("Illuminate\\", "Laravel"),
    ("Rails.root:", "Rails"),
    ("Werkzeug Debugger", "Flask"),
];

pub async fn check(visitor: &Visitor<'_>, site: &Site, results: &mut Results) {
    if results.wants(&["private-file"]) {
        private_files(visitor, site, results).await;
    }
    if results.wants(&["folder-list"]) {
        folders(visitor, site, results).await;
    }
    if results.wants(&["debug-page"]) {
        debug_pages(visitor, site, results).await;
    }
}

/// Counts what was found and what failed, so that a failure is never "passed".
#[derive(Default)]
struct Tally {
    found: bool,
    failed: Option<String>,
}

impl Tally {
    /// The page, if the server really gave one.
    fn page(&mut self, answer: Result<Answer, NoAnswer>) -> Option<Answer> {
        match answer {
            Ok(page) if page.status.is_server_error() => {
                self.failed = Some(format!("the server gave error {}", page.status.as_u16()));
                None
            }
            Ok(page) => Some(page),
            Err(why) => {
                self.failed = Some(why.to_string());
                None
            }
        }
    }

    fn finish(self, check: &'static str, site: &Site, results: &mut Results) {
        let place = site.url.as_str();
        match self.failed {
            Some(why) => {
                let why = format!("not every address answered: {why}");
                results.not_checked(check, place, &why);
            }
            None if !self.found => results.passed(check, place),
            None => {}
        }
    }
}

async fn private_files(visitor: &Visitor<'_>, site: &Site, results: &mut Results) {
    let mut tally = Tally::default();
    for (path, sign) in PRIVATE {
        let Some(url) = site.at(path) else { continue };
        let Some(page) = tally.page(visitor.get(&url, &Ask::PEEK).await) else {
            continue;
        };
        if page.status.is_success() && sign.fits(&page) {
            tally.found = true;
            let saw = "anyone can download it. I read only the first part and saved nothing";
            results.problem("private-file", url.as_str(), saw, Certainty::Proven);
        } else {
            results.now_fine("private-file", url.as_str());
        }
    }
    tally.finish("private-file", site, results);
}

async fn folders(visitor: &Visitor<'_>, site: &Site, results: &mut Results) {
    let mut tally = Tally::default();
    for path in FOLDERS {
        let Some(url) = site.at(path) else { continue };
        let Some(page) = tally.page(visitor.get(&url, &Ask::PEEK).await) else {
            continue;
        };
        let text = page.text().to_lowercase();
        let is_list = text.contains("<title>index of /") || text.contains("<h1>index of /");
        if page.status.is_success() && is_list {
            tally.found = true;
            let saw = "it lists the files inside";
            results.problem("folder-list", url.as_str(), saw, Certainty::Proven);
        } else {
            results.now_fine("folder-list", url.as_str());
        }
    }
    tally.finish("folder-list", site, results);
}

async fn debug_pages(visitor: &Visitor<'_>, site: &Site, results: &mut Results) {
    let mut tally = Tally::default();
    for (path, sign) in DEBUG {
        let Some(url) = site.at(path) else { continue };
        let Some(page) = tally.page(visitor.get(&url, &Ask::PEEK).await) else {
            continue;
        };
        if page.status.is_success() && page.text().contains(sign) {
            tally.found = true;
            let saw = "it shows internal settings";
            results.problem("debug-page", url.as_str(), saw, Certainty::Proven);
        } else {
            results.now_fine("debug-page", url.as_str());
        }
    }
    if let Some(url) = site.at(NOWHERE) {
        // The error page of a framework is long, so read a whole page here. An
        // error 500 is fine too: some frameworks show their debug page with it.
        match visitor.get(&url, &Ask::PAGE).await {
            Ok(page) => {
                let text = page.text();
                let sign = DEBUG_SIGNS.iter().find(|(sign, _)| text.contains(sign));
                if let Some((_, framework)) = sign {
                    tally.found = true;
                    let saw = format!("the error page shows the debug mode of {framework}");
                    results.problem("debug-page", site.url.as_str(), &saw, Certainty::Proven);
                } else {
                    results.now_fine("debug-page", site.url.as_str());
                }
            }
            Err(why) => tally.failed = Some(why.to_string()),
        }
    }
    tally.finish("debug-page", site, results);
}

impl Sign {
    fn fits(&self, page: &Answer) -> bool {
        let text = page.text();
        match self {
            Sign::Starts(bytes) => page.body.starts_with(bytes),
            Sign::Contains(word) => text.contains(word) && !looks_like_html(&text),
            Sign::Settings => {
                !looks_like_html(&text)
                    && Regex::new(r"(?m)^\s*(export\s+)?[A-Za-z_][A-Za-z0-9_]*\s*=")
                        .is_ok_and(|line| line.is_match(&text))
            }
            Sign::GitHead => is_git_head(text.trim()),
        }
    }
}

/// `ref: refs/heads/main`, or a long number of a commit. The master key of
/// Rails looks the same: 32 signs from 0 to 9 and a to f.
fn is_git_head(text: &str) -> bool {
    text.starts_with("ref: refs/")
        || (matches!(text.len(), 32 | 40) && text.chars().all(|c| c.is_ascii_hexdigit()))
}

fn looks_like_html(text: &str) -> bool {
    text.trim_start().starts_with('<')
}
