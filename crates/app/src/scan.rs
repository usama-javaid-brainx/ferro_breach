//! `ferrobreach checks`, `ferrobreach scan` and `ferrobreach verify`.

use std::collections::HashSet;
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use anstream::{eprintln, println};
use ferrobreach_core::activity::ActivityLog;
use ferrobreach_core::checklist::{Check, Wish};
use ferrobreach_core::results::{LEFT_OUT, Outcome};
use ferrobreach_core::scope::{AllowedHost, Level, Scope};
use ferrobreach_core::store::{Finding, Kind, Status, Store};
use ferrobreach_web::{Outside, Scan};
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

pub fn run(
    scope_file: &Path,
    data: &Path,
    asked: &str,
    ports: &[u16],
    wish: &Wish,
) -> Result<(), Box<dyn Error>> {
    // Choices first, because a typing mistake should stop everything.
    let chosen = cards()?.choose(wish)?;
    let mut gate = Gate::open(scope_file, data, "scan", asked)?;
    if !ports.is_empty() {
        gate.hosts = gate
            .hosts
            .into_iter()
            .map(|h| h.only_ports(ports))
            .collect();
        if gate.hosts.iter().all(|h| h.ports() == Some(&[])) {
            return Err("your scope file does not allow these ports".into());
        }
    }
    let mut store = Store::open(data)?;
    let before = store.findings(&gate.target)?;
    let open = before.iter().filter(|f| f.status == Status::Open);
    let scan = gate.scan(&chosen, open)?;
    let now = Timestamp::now();
    store.save(&gate.target, now, Kind::Scan, scan.requests, &scan.results)?;
    let Some(saved) = store.last_scan(Some(&gate.target))? else {
        return Err("the results were not saved".into());
    };
    let overview = Overview::of(&store, saved)?;
    let known: HashSet<i64> = before.iter().map(|f| f.number).collect();
    show(&overview, &known, scan.sites.len());
    Ok(())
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
    let scan = gate.scan(&[card.id], std::iter::once(&before))?;
    let results: Vec<_> = scan
        .results
        .into_iter()
        .filter(|r| r.check == card.id)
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

    let here = results.iter().find(|r| r.place == before.place);
    let clear = here.is_some_and(|r| !matches!(r.outcome, Outcome::NotChecked(_)));
    if !clear {
        let why = results.iter().find_map(|r| match &r.outcome {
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
            println!("           {GOOD}No longer applies{GOOD:#} at this place");
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// An open gate: the tickets, and the log that every request is written to.
struct Gate {
    target: String,
    hosts: Vec<AllowedHost>,
    log: ActivityLog,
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
        if tickets.hosts.is_empty() {
            return Err("this target has no hosts. AWS checks come with milestone AWS M1".into());
        }
        Ok(Gate {
            target: tickets.target,
            hosts: tickets.hosts,
            log,
        })
    }

    /// Keep only the host, and if possible the port, of one old problem.
    fn narrow(&mut self, card: &Check, place: &str) -> Result<(), Box<dyn Error>> {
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
    ) -> Result<Scan, Box<dyn Error>> {
        let checklist = cards()?;
        let known = open
            .filter_map(|f| Some((checklist.find(&f.check)?.id, f.place.clone())))
            .collect();
        let write_log = |what: &str, place: &str| {
            self.log
                .record(Timestamp::now(), what, place, "sent", &[])
                .map_err(|e| e.to_string())
        };
        let tell = |text: &str| eprintln!("{QUIET}... {}{QUIET:#}", clean(text));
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
                known,
                checklist,
                &outside,
                &write_log,
                &tell,
            )
            .await
        })?;
        Ok(scan)
    }
}

/// The result of a scan in the terminal.
fn show(all: &Overview, known: &HashSet<i64>, sites: usize) {
    println!(
        "\n{BOLD}Ferrobreach   {}{BOLD:#}   {}",
        clean(&all.target),
        in_words(&all.scan.time)
    );
    println!(
        "{sites} {}, {} requests. I only looked and changed nothing.\n",
        if sites == 1 { "website" } else { "websites" },
        all.scan.requests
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
    println!("checks can see from outside.");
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
