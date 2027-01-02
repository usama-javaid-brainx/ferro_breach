//! `ferrobreach checks`, `ferrobreach scan` and `ferrobreach verify`.

use std::collections::HashSet;
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use anstream::{eprintln, println};
use ferrobreach_code::lists::{self, Lists};
use ferrobreach_core::activity::ActivityLog;
use ferrobreach_core::checklist::{Check, Severity, Wish};
use ferrobreach_core::results::{CheckResult, LEFT_OUT, Outcome};
use ferrobreach_core::scope::{AllowedFolder, AllowedHost, AllowedImage, Level, Scope};
use ferrobreach_core::store::{Finding, Kind, Status, Store};
use ferrobreach_web::Outside;
use jiff::{Timestamp, ZonedDateTime};
use url::Url;

use crate::clean;
use crate::overview::{Overview, Problem, cards, in_words, sure};
use crate::paint::{self, BOLD, GOOD, QUIET, WORST_FIRST};

pub fn show_checks() -> Result<(), Box<dyn Error>> {
    let list = cards()?;
    let mut group = "";
    for check in list.all() {
        if check.group != group {
            group = &check.group;
            println!("\n{BOLD}{}{BOLD:#}", group.to_uppercase());
        }
        let colour = paint::of(check.severity);
        println!(
            "  {:<22} {colour}{:<9}{colour:#} {}",
            check.id,
            check.severity.word(),
            check.title
        );
    }
    println!("\n{} checks. Choose by name or group:", list.all().len());
    println!("  ferrobreach scan my-lab --only cookies,private-file");
    Ok(())
}

/// The choices of one scan.
pub struct How<'a> {
    pub ports: &'a [u16],
    pub wish: &'a Wish,
    pub offline: bool,
    /// The gate for a build server: stop for new problems that are this bad.
    pub fail_on: Option<Severity>,
}

/// What a build server gets when the gate stays closed. 1 means an error.
const GATE_CLOSED: u8 = 2;

pub fn run(
    scope_file: &Path,
    data: &Path,
    asked: &str,
    how: &How<'_>,
) -> Result<ExitCode, Box<dyn Error>> {
    // Choices first, because a typing mistake should stop everything.
    let chosen = cards()?.choose(how.wish)?;
    let mut gate = Gate::open(scope_file, data, "scan", asked)?;
    gate.offline = how.offline;
    if !how.ports.is_empty() {
        gate.hosts = gate
            .hosts
            .into_iter()
            .map(|h| h.only_ports(how.ports))
            .collect();
        if gate.hosts.iter().all(|h| h.ports() == Some(&[])) {
            return Err("your scope file does not allow these ports".into());
        }
    }
    let mut store = Store::open(data)?;
    let before = store.findings(&gate.target)?;
    let unclear_before = match store.last_scan(Some(&gate.target))? {
        Some(scan) => Some(store.rest(&scan)?.not_checked),
        None => None,
    };
    let open: Vec<&Finding> = before.iter().filter(|f| f.status == Status::Open).collect();
    let done = gate.scan(&chosen, open.iter().copied())?;
    let now = Timestamp::now();
    store.save(&gate.target, now, Kind::Scan, done.requests, &done.results)?;
    let Some(saved) = store.last_scan(Some(&gate.target))? else {
        return Err("the results were not saved".into());
    };
    let unclear_now = store.rest(&saved)?.not_checked;
    let overview = Overview::of(&store, saved)?;
    let known: HashSet<i64> = before.iter().map(|f| f.number).collect();
    show(&overview, &known, &done);

    let Some(limit) = how.fail_on else {
        return Ok(ExitCode::SUCCESS);
    };
    let mut reasons = done.trouble;
    for problem in &overview.open {
        // A key that moved from the code to the history is not a new problem.
        let same = |f: &&Finding| {
            let group = cards()
                .ok()
                .and_then(|c| c.find(&f.check))
                .map(|c| &c.group);
            f.place == problem.finding.place && group == Some(&problem.card.group)
        };
        if problem.card.severity >= limit && !open.iter().any(same) {
            reasons.push(format!(
                "new: {}  {}  {}",
                problem.card.severity.word(),
                problem.card.title,
                problem.finding.place
            ));
        }
    }
    // Otherwise a broken file could hide a problem from the gate.
    if let Some(old) = unclear_before {
        for line in unclear_now.iter().filter(|l| !old.contains(l)) {
            reasons.push(format!(
                "not checked: {}  {}  {}",
                line.check, line.place, line.why
            ));
        }
    }
    if reasons.is_empty() {
        println!(
            "\n{GOOD}GATE OPEN{GOOD:#}  nothing new that is {} or worse",
            limit.word()
        );
        return Ok(ExitCode::SUCCESS);
    }
    let bad = paint::of(Severity::Critical);
    println!("\n{bad}GATE CLOSED{bad:#}");
    for reason in reasons {
        println!("  {}", clean(&reason));
    }
    Ok(ExitCode::from(GATE_CLOSED))
}

/// Look at one problem again. The exit code says if it is gone.
pub fn verify(scope_file: &Path, data: &Path, number: i64) -> Result<ExitCode, Box<dyn Error>> {
    let mut store = Store::open(data)?;
    let before = store.finding(number)?;
    let Some(card) = cards()?.find(&before.check) else {
        return Err("this version has no such check any more".into());
    };
    let mut gate = Gate::open(scope_file, data, "verify", &before.target)?;
    gate.narrow(card, &before.place)?;
    // In files, one problem can become another: a key that you delete is still
    // in the history. So the whole group looks again.
    let related: Vec<&'static str> = cards()?
        .all()
        .iter()
        .filter(|c| c.id == card.id || c.part() == "code" && c.group == card.group)
        .map(|c| c.id)
        .collect();
    let scan = gate.scan(&related, std::iter::once(&before))?;
    let results: Vec<_> = scan
        .results
        .into_iter()
        .filter(|r| related.contains(&r.check))
        .collect();
    let now = Timestamp::now();
    store.save(&gate.target, now, Kind::Verify, scan.requests, &results)?;
    let after = store.finding(number)?;

    println!("\n{BOLD}{}{BOLD:#}  {}", before.name(), card.title);
    println!("  {}", clean(&before.place));
    println!("\n  Before   {}", in_words(&before.last_checked));
    let saw = match before.status {
        Status::Open => format!(": {}", clean(&before.saw)),
        Status::Fixed | Status::Gone => String::new(),
    };
    println!("           {}{saw}", before.status.word());
    println!("  Now      {}", in_words(&now.to_string()));

    let mine = || results.iter().filter(|r| r.check == card.id);
    let here = mine().find(|r| r.place == before.place);
    let clear = here.is_some_and(|r| !matches!(r.outcome, Outcome::NotChecked(_)));
    if !clear {
        let why = mine().find_map(|r| match &r.outcome {
            Outcome::NotChecked(why) => Some(why.as_str()),
            _ => None,
        });
        let why = why.unwrap_or("nothing answered at this place");
        println!("           {BOLD}Not checked{BOLD:#}: {}", clean(why));
        println!("\nI can't say if it is repaired, so nothing changes.");
        return Ok(ExitCode::FAILURE);
    }
    match after.status {
        Status::Open => {
            let bad = paint::of(card.severity);
            println!("           {bad}Still open{bad:#}: {}", clean(&after.saw));
            println!("\nNext: ferrobreach fix {}", after.name());
            Ok(ExitCode::FAILURE)
        }
        Status::Fixed => {
            println!("           {GOOD}Fixed{GOOD:#}: the same check found nothing wrong here");
            Ok(ExitCode::SUCCESS)
        }
        Status::Gone => {
            let all = store.findings(&gate.target)?;
            let other = |f: &&Finding| f.place == before.place && f.status == Status::Open;
            if let Some(other) = all.iter().find(other) {
                let title = cards()?.find(&other.check).map_or("", |c| c.title.as_str());
                println!("           {BOLD}Now another problem{BOLD:#}: {title}");
                println!("\nNext: ferrobreach fix {}", other.name());
                return Ok(ExitCode::FAILURE);
            }
            println!("           {GOOD}No longer applies{GOOD:#} at this place");
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// An open gate: the tickets, and the log that every request is written to.
struct Gate {
    target: String,
    hosts: Vec<AllowedHost>,
    folders: Vec<AllowedFolder>,
    images: Vec<AllowedImage>,
    offline: bool,
    log: ActivityLog,
}

/// The end of a scan, from outside and inside the code.
#[derive(Default)]
struct Done {
    results: Vec<CheckResult>,
    requests: u32,
    /// What was looked at, such as "1 website".
    looked_at: Vec<String>,
    trouble: Vec<String>,
}

fn count(number: usize, word: &str) -> String {
    let more = if number == 1 { "" } else { "s" };
    format!("{number} {word}{more}")
}

impl Gate {
    fn open(
        scope_file: &Path,
        data: &Path,
        action: &str,
        asked: &str,
    ) -> Result<Gate, Box<dyn Error>> {
        let scope = Scope::load(scope_file)?;
        let log = ActivityLog::open(data)?;
        let today = ZonedDateTime::now().date();
        let answer = scope.allow(asked, Level::Look, today);
        let result = if answer.is_ok() { "allowed" } else { "refused" };
        log.record(Timestamp::now(), action, asked, result, &[])?;
        let tickets = answer?;
        if tickets.hosts.is_empty() && tickets.folders.is_empty() && tickets.images.is_empty() {
            let why = "this target has no hosts, code or images. AWS checks come with AWS M1";
            return Err(why.into());
        }
        Ok(Gate {
            target: tickets.target,
            hosts: tickets.hosts,
            folders: tickets.folders,
            images: tickets.images,
            offline: false,
            log,
        })
    }

    /// Keep only the host, and if possible the port, of one old problem.
    fn narrow(&mut self, card: &Check, place: &str) -> Result<(), Box<dyn Error>> {
        if card.part() == "code" {
            self.images.retain(|i| {
                place == format!("image {}", i.name())
                    || place.starts_with(&format!("image {}: ", i.name()))
            });
            self.folders
                .retain(|f| place.starts_with(&format!("{}/", f.name())));
            if self.images.is_empty() && self.folders.is_empty() {
                return Err(format!("{} is no longer in your scope file", clean(place)).into());
            }
            return Ok(());
        }
        // DNS names belong to the domain, not to one host of the scope file.
        if card.group == "dns" {
            return Ok(());
        }
        let url = Url::parse(place).ok().filter(|u| u.has_host());
        let host = match &url {
            Some(url) => url.host_str().unwrap_or_default().to_string(),
            None if card.group == "ports" => match place.rsplit_once(':') {
                Some((host, port)) if port.parse::<u16>().is_ok() => host.to_string(),
                _ => place.to_string(),
            },
            None => place.to_string(),
        };
        let host = host.trim_matches(['[', ']']);
        self.hosts.retain(|ticket| ticket.name() == host);
        if let Some(port) = url.and_then(|u| u.port_or_known_default()) {
            let hosts = std::mem::take(&mut self.hosts).into_iter();
            self.hosts = hosts.map(|h| h.only_ports(&[port])).collect();
        }
        if self.hosts.iter().all(|h| h.ports() == Some(&[])) {
            return Err(format!("{} is no longer in your scope file", clean(place)).into());
        }
        Ok(())
    }

    fn scan<'f>(
        &self,
        chosen: &[&'static str],
        open: impl Iterator<Item = &'f Finding>,
    ) -> Result<Done, Box<dyn Error>> {
        let checklist = cards()?;
        let (web, code): (Vec<_>, Vec<_>) = open
            .filter_map(|f| Some((checklist.find(&f.check)?, f.place.clone())))
            .partition(|(check, _)| check.part() == "web");
        let ids = |list: Vec<(&'static Check, String)>| {
            list.into_iter().map(|(check, place)| (check.id, place))
        };
        let (web, code) = (ids(web).collect(), ids(code).collect());
        let wants = |part: &str| checklist.of_part(part).any(|c| chosen.contains(&c.id));
        let write_log = |what: &str, place: &str| {
            self.log
                .record(Timestamp::now(), what, place, "sent", &[])
                .map_err(|e| e.to_string())
        };
        let tell = |text: &str| eprintln!("{QUIET}... {}{QUIET:#}", clean(text));
        let mut done = Done::default();

        if wants("web") && !self.hosts.is_empty() {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            let hosts = self.hosts.clone();
            let scan = runtime.block_on(async {
                let outside = Outside::real();
                ferrobreach_web::scan(
                    &self.target,
                    hosts,
                    chosen,
                    web,
                    checklist,
                    &outside,
                    &write_log,
                    &tell,
                )
                .await
            })?;
            done.looked_at.push(count(scan.sites.len(), "website"));
            done.looked_at
                .push(count(scan.requests as usize, "request"));
            done.requests = scan.requests;
            done.results = scan.results;
        } else {
            done.skip("web", chosen, &self.target, "your scope file names no host")?;
        }

        if wants("code") && !(self.folders.is_empty() && self.images.is_empty()) {
            let folder = lists::usual_folder().ok_or("I don't know where to save the lists")?;
            let mut lists = Lists::new(folder, self.offline, &write_log, &tell);
            let places = self.folders.iter().map(|f| f.path().display().to_string());
            for place in places.chain(self.images.iter().map(|i| i.name().to_string())) {
                self.log
                    .record(Timestamp::now(), "read", &place, "done", &[])?;
            }
            let scan = ferrobreach_code::scan(
                &self.target,
                &self.folders,
                &self.images,
                chosen,
                code,
                checklist,
                &mut lists,
                &tell,
            );
            if !self.folders.is_empty() {
                done.looked_at.push(count(scan.files, "file"));
            }
            if !self.images.is_empty() {
                done.looked_at
                    .push(count(self.images.len(), "Docker image"));
            }
            done.results.extend(scan.results);
            done.trouble = scan.trouble;
        } else {
            let why = "your scope file names no code folder and no Docker image";
            done.skip("code", chosen, &self.target, why)?;
        }
        Ok(done)
    }
}

impl Done {
    /// Every check must leave a trace, also when its whole part did not run.
    fn skip(
        &mut self,
        part: &str,
        chosen: &[&'static str],
        target: &str,
        why: &str,
    ) -> Result<(), Box<dyn Error>> {
        for check in cards()?.of_part(part) {
            let why = if chosen.contains(&check.id) {
                why
            } else {
                LEFT_OUT
            };
            self.results.push(CheckResult {
                check: check.id,
                place: target.to_string(),
                outcome: Outcome::NotChecked(why.to_string()),
            });
        }
        Ok(())
    }
}

/// The result of a scan in the terminal.
fn show(all: &Overview, known: &HashSet<i64>, done: &Done) {
    println!(
        "\n{BOLD}Ferrobreach   {}{BOLD:#}   {}",
        clean(&all.target),
        in_words(&all.scan.time)
    );
    println!(
        "{}. I only looked and changed nothing.\n",
        done.looked_at.join(", ")
    );
    show_bars(all);
    let mut shown = "";
    for problem in &all.open {
        if problem.card.id != shown {
            shown = problem.card.id;
            show_group(all, problem.card, known);
        }
    }
    if let Some(worst) = all.worst() {
        println!("\n{BOLD}FIX THIS FIRST{BOLD:#}");
        println!("  {}  {}", worst.finding.name(), worst.card.title);
    }
    show_rest(all);
    println!("\n{BOLD}NEXT{BOLD:#}");
    if let Some(worst) = all.worst() {
        let name = worst.finding.name();
        println!("  ferrobreach fix {name}       how to repair it, step by step");
        println!("  ferrobreach verify {name}    check it again after the fix");
    }
    println!("  ferrobreach view             see everything in a visual screen");
    println!("  ferrobreach report --open    see everything in your browser");
    println!("\nThis is not proof that everything is safe. It shows only what these");
    println!("checks can see.");
}

pub fn show_bars(all: &Overview) {
    println!("{BOLD}OPEN PROBLEMS {}{BOLD:#}", all.open.len());
    let most = WORST_FIRST.map(|s| all.count(s)).into_iter().max();
    for severity in WORST_FIRST {
        let count = all.count(severity);
        let colour = paint::of(severity);
        println!(
            "  {:<9} {count:>3}  {colour}{}{colour:#}",
            severity.word(),
            paint::bar(count, most.unwrap_or(0), 30)
        );
    }
}

/// One kind of problem, with every place where it is.
fn show_group(all: &Overview, card: &Check, known: &HashSet<i64>) {
    let colour = paint::of(card.severity);
    println!(
        "\n{colour}{:<9}{colour:#} {BOLD}{}{BOLD:#}",
        card.severity.word(),
        card.title
    );
    for Problem { finding, .. } in all.open.iter().filter(|p| p.card.id == card.id) {
        // In the first scan everything is new, so the word would say nothing.
        let new = if known.is_empty() || known.contains(&finding.number) {
            ""
        } else {
            "  new"
        };
        println!("  {}  {}{new}", finding.name(), clean(&finding.place));
        println!(
            "          {QUIET}{}: {}{QUIET:#}",
            sure(finding),
            clean(&finding.saw)
        );
    }
    println!("{}", paint::wrap(&format!("Fix: {}", card.fix), 2));
}

fn show_rest(all: &Overview) {
    let repaired = all.closed.len();
    if repaired > 0 {
        println!(
            "\n{GOOD}REPAIRED {repaired}{GOOD:#}   see them with: ferrobreach report --repaired"
        );
    }
    if all.older() > 0 {
        println!(
            "\n{} open problems are from an earlier scan. This time I did not look at them.",
            all.older()
        );
    }
    let count: usize = all.not_checked.iter().map(|r| r.checks.len()).sum();
    println!("\n{BOLD}NOT CHECKED {count}{BOLD:#}");
    for reason in &all.not_checked {
        if reason.why == LEFT_OUT {
            println!("  You left out {} checks.", reason.checks.len());
            continue;
        }
        println!("  {}: {}", clean(&reason.place), clean(&reason.why));
        println!(
            "{QUIET}{}{QUIET:#}",
            paint::wrap(&reason.checks.join(", "), 4)
        );
    }
    println!(
        "\n{BOLD}PASSED {}{BOLD:#}   {QUIET}does not apply {}{QUIET:#}",
        all.passed, all.does_not_apply
    );
}
