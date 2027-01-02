//! `ferrobreach report`: the saved results as a file.

use std::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};

use askama::Template;
use base64::prelude::{BASE64_STANDARD, Engine};
use clap::ValueEnum;
use ferrobreach_core::checklist::Severity;
use ferrobreach_core::store::{Finding, Status};
use jiff::ZonedDateTime;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::overview::{Overview, Problem, in_words, sure};
use crate::paint::WORST_FIRST;

const STYLE: &str = include_str!("../templates/report.css");
const SCRIPT: &str = include_str!("../templates/report.js");

#[derive(Debug, Clone, Copy, PartialEq, ValueEnum)]
pub enum Format {
    /// A page for your browser. Works offline
    Html,
    /// For a spreadsheet
    Csv,
    /// For your own programs
    Json,
    /// For GitHub and other tools
    Sarif,
}

pub enum Kind {
    Results(Format),
    Repaired,
}

pub fn run(
    data: &Path,
    target: Option<&str>,
    kind: Kind,
    output: Option<&Path>,
    open: bool,
) -> Result<(), Box<dyn Error>> {
    let all = Overview::load(data, target)?;
    let (text, name, ending) = match kind {
        Kind::Results(Format::Html) => (page(&all)?, "results", "html"),
        Kind::Results(Format::Csv) => (csv(&all), "results", "csv"),
        Kind::Results(Format::Json) => (to_text(&json_report(&all))?, "results", "json"),
        Kind::Results(Format::Sarif) => (to_text(&sarif(&all))?, "results", "sarif"),
        Kind::Repaired => (repaired_page(&all)?, "repaired", "html"),
    };
    let file = match output {
        Some(file) => file.to_path_buf(),
        None => {
            // The private folder, so that a report does not land in Git by accident.
            let folder = data.join("reports");
            ferrobreach_core::private::make_private_folder(&folder)?;
            let now = ZonedDateTime::now().strftime("%Y-%m-%d-%H%M%S").to_string();
            folder.join(format!("{}-{name}-{now}.{ending}", file_name(&all.target)))
        }
    };
    write_new(&file, &text)?;
    println!("Written: {}", file.display());
    if !all.open.is_empty() {
        println!("It shows an attacker where to begin, so think before you share it.");
    }
    if open {
        open_in_browser(&file)?;
    }
    Ok(())
}

/// Only letters, numbers, - and _, so a name can't lead to another folder.
fn file_name(target: &str) -> String {
    let fine = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    target
        .chars()
        .map(|c| if fine(c) { c } else { '-' })
        .collect()
}

/// A new file that only your own user can open.
fn write_new(file: &Path, text: &str) -> Result<(), Box<dyn Error>> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut new = options
        .open(file)
        .map_err(|e| format!("I can't write {}: {e}", file.display()))?;
    new.write_all(text.as_bytes())?;
    Ok(())
}

fn open_in_browser(file: &Path) -> Result<(), Box<dyn Error>> {
    // The whole path, so that a name that begins with - is no option.
    let file: PathBuf = file.canonicalize()?;
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let started = std::process::Command::new(program).arg(&file).status();
    if !started.is_ok_and(|s| s.success()) {
        println!("I can't open a browser here. Open the file yourself.");
    }
    Ok(())
}

/// The browser runs only the style and the script with exactly these hashes.
/// So even text from a hostile site that slips through could never run.
fn rules() -> String {
    let hash = |text: &str| BASE64_STANDARD.encode(Sha256::digest(text.as_bytes()));
    format!(
        "default-src 'none'; style-src 'sha256-{}'; script-src 'sha256-{}'; \
         base-uri 'none'; form-action 'none'",
        hash(STYLE),
        hash(SCRIPT)
    )
}

struct Bar {
    word: &'static str,
    class: String,
    count: usize,
    /// Out of 100.
    width: usize,
}

fn class(severity: &Severity) -> String {
    severity.word().to_lowercase()
}

#[derive(Template)]
#[template(path = "report.html")]
struct Page<'a> {
    all: &'a Overview,
    bars: Vec<Bar>,
    rules: String,
    style: &'static str,
    script: &'static str,
    when: String,
    version: &'static str,
}

fn page(all: &Overview) -> Result<String, askama::Error> {
    let most = WORST_FIRST.map(|s| all.count(s)).into_iter().max();
    let bars = WORST_FIRST
        .into_iter()
        .map(|severity| {
            let count = all.count(severity);
            Bar {
                word: severity.word(),
                class: class(&severity),
                count,
                width: count * 100 / most.unwrap_or(0).max(1),
            }
        })
        .collect();
    Page {
        all,
        bars,
        rules: rules(),
        style: STYLE,
        script: SCRIPT,
        when: in_words(&all.scan.time),
        version: env!("CARGO_PKG_VERSION"),
    }
    .render()
}

#[derive(Template)]
#[template(path = "repaired.html")]
struct RepairedPage<'a> {
    all: &'a Overview,
    groups: [(&'static str, Vec<&'a Problem>); 2],
    rules: String,
    style: &'static str,
    when: String,
    version: &'static str,
}

fn repaired_page(all: &Overview) -> Result<String, askama::Error> {
    let (fixed, gone) = all
        .closed
        .iter()
        .partition(|p| p.finding.status == Status::Fixed);
    RepairedPage {
        all,
        groups: [("Fixed", fixed), ("No longer applies", gone)],
        rules: rules(),
        style: STYLE,
        when: in_words(&ZonedDateTime::now().timestamp().to_string()),
        version: env!("CARGO_PKG_VERSION"),
    }
    .render()
}

fn to_text(value: &Value) -> serde_json::Result<String> {
    serde_json::to_string_pretty(value)
}

fn json_report(all: &Overview) -> Value {
    let one = |p: &Problem| {
        let Finding {
            number: _,
            target: _,
            check,
            place,
            saw,
            certainty: _,
            first_seen,
            last_seen,
            status,
            last_checked,
        } = &p.finding;
        json!({
            "id": p.finding.name(),
            "check": check,
            "title": p.card.title,
            "severity": p.card.severity.word(),
            "status": status.word(),
            "certainty": sure(&p.finding),
            "place": place,
            "saw": saw,
            "why": p.card.why,
            "fix": p.card.fix,
            "first_seen": first_seen,
            "last_seen": last_seen,
            "last_checked": last_checked,
        })
    };
    let not_checked: Vec<Value> = all
        .not_checked
        .iter()
        .map(|r| json!({ "place": r.place, "why": r.why, "checks": r.checks }))
        .collect();
    json!({
        "format": 1,
        "tool": { "name": "Ferrobreach", "version": env!("CARGO_PKG_VERSION") },
        "target": all.target,
        "scanned": all.scan.time,
        "problems": all.open.iter().chain(&all.closed).map(one).collect::<Vec<_>>(),
        "not_checked": not_checked,
        "passed": all.passed,
        "does_not_apply": all.does_not_apply,
    })
}

/// SARIF 2.1.0, the format that GitHub and many editors can read.
fn sarif(all: &Overview) -> Value {
    let level = |s: Severity| match s {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low => "note",
    };
    // GitHub sorts by this number, from 0 to 10.
    let number = |s: Severity| match s {
        Severity::Critical => "9.5",
        Severity::High => "8.0",
        Severity::Medium => "5.0",
        Severity::Low => "2.0",
    };
    let mut rules: Vec<Value> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for Problem { card, .. } in &all.open {
        if seen.contains(&card.id) {
            continue;
        }
        seen.push(card.id);
        rules.push(json!({
            "id": card.id,
            "shortDescription": { "text": card.title },
            "fullDescription": { "text": card.why },
            "help": { "text": card.fix },
            "defaultConfiguration": { "level": level(card.severity) },
            "properties": {
                "tags": ["security"],
                "security-severity": number(card.severity),
            },
        }));
    }
    let results: Vec<Value> = all
        .open
        .iter()
        .map(|p| {
            json!({
                "ruleId": p.card.id,
                "level": level(p.card.severity),
                "message": { "text": format!("{}: {}", p.card.title, p.finding.saw) },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": as_uri(p) },
                        "region": { "startLine": line_in(&p.finding.saw) },
                    },
                    "logicalLocations": [{ "fullyQualifiedName": p.finding.place }],
                }],
                "partialFingerprints": {
                    "ferrobreach/v1": format!("{}|{}", p.card.id, p.finding.place),
                },
            })
        })
        .collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": {
                "name": "Ferrobreach",
                "version": env!("CARGO_PKG_VERSION"),
                "rules": rules,
            }},
            "results": results,
        }],
    })
}

/// `shop.example:5432` is no web address, so it gets a simple valid one.
fn as_uri(problem: &Problem) -> String {
    let place = problem.finding.place.as_str();
    if problem.card.part() == "code" && !place.starts_with("image ") {
        // `my-shop/config/app.rb: AWS key` becomes `config/app.rb`, from the
        // folder on, because GitHub looks for the file there.
        let path = place.split(": ").next().unwrap_or(place);
        let path = path.split_once('/').map_or(path, |(_, inside)| inside);
        return path.replace('%', "%25").replace(' ', "%20");
    }
    let place = place.replace(' ', "/");
    match url::Url::parse(&place) {
        Ok(url) if url.has_host() => url.to_string(),
        _ if problem.card.part() == "code" => format!("docker://{}", place.replace(": ", "/")),
        _ => format!("tcp://{place}"),
    }
}

/// `line 12: ...` means line 12. A problem without a line gets the first one.
fn line_in(saw: &str) -> usize {
    let number = saw.strip_prefix("line ").and_then(|s| s.split(':').next());
    number.and_then(|n| n.parse().ok()).unwrap_or(1)
}

fn csv(all: &Overview) -> String {
    let mut text = String::from(
        "Number,Severity,Status,Problem,Place,Certainty,What I saw,Why it matters,Fix,\
         First seen,Last checked\r\n",
    );
    for p in all.open.iter().chain(&all.closed) {
        let cells = [
            p.finding.name().as_str(),
            p.card.severity.word(),
            p.finding.status.word(),
            &p.card.title,
            &p.finding.place,
            sure(&p.finding),
            &p.finding.saw,
            &p.card.why,
            &p.card.fix,
            &p.finding.first_seen,
            &p.finding.last_checked,
        ]
        .map(cell);
        text.push_str(&cells.join(","));
        text.push_str("\r\n");
    }
    text
}

/// A spreadsheet runs a cell that begins with `=`. A hostile site could use
/// that, so such a cell gets a ' in front.
fn cell(text: &str) -> String {
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    let risky = text.trim_start().starts_with(['=', '+', '-', '@']);
    let start = if risky { "'" } else { "" };
    format!("\"{start}{}\"", text.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_help::overview;

    #[test]
    fn text_from_a_hostile_site_never_becomes_part_of_the_page() {
        for page in [
            page(&overview()).unwrap(),
            repaired_page(&overview()).unwrap(),
        ] {
            assert!(!page.contains("<img"), "the text must be escaped");
            assert!(page.contains("&#60;img") || page.contains("&lt;img"));
        }
    }

    #[test]
    fn the_page_loads_nothing_from_outside() {
        let page = page(&overview()).unwrap();
        for bad in [
            "<script src",
            "<link",
            "<iframe",
            "href=",
            "@import",
            "url(",
        ] {
            assert!(!page.contains(bad), "{bad}");
        }
        assert!(page.contains("default-src &#39;none&#39;") || page.contains("default-src 'none'"));
    }

    #[test]
    fn a_spreadsheet_never_runs_a_cell() {
        assert_eq!(cell("=1+1"), "\"'=1+1\"");
        assert_eq!(cell(" @x"), "\"' @x\"");
        assert_eq!(cell("say \"hi\""), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn sarif_has_only_open_problems_with_valid_places() {
        let report = sarif(&overview());
        let results = report["runs"][0]["results"].as_array().unwrap();
        assert_eq!(results.len(), 2);
        for result in results {
            let uri = &result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"];
            assert!(url::Url::parse(uri.as_str().unwrap()).is_ok(), "{uri}");
        }
    }

    #[test]
    fn names_stay_in_their_folder() {
        assert_eq!(file_name("../../etc/x y"), "------etc-x-y");
    }

    #[test]
    fn an_existing_file_is_never_replaced() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a.html");
        write_new(&file, "one").unwrap();
        assert!(write_new(&file, "two").is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "one");
    }
}
