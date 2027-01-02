//! `ferrobreach checks` and `ferrobreach scan`.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::time::Instant;

use ferrobreach_core::activity::ActivityLog;
use ferrobreach_core::checklist::{Check, Checklist, Severity, Wish};
use ferrobreach_core::results::{Certainty, CheckResult, Outcome};
use ferrobreach_core::scope::{Level, Scope};
use ferrobreach_web::{Outside, Scan};
use jiff::{Timestamp, ZonedDateTime};

use ferrobreach_core::results::LEFT_OUT;

use crate::clean;

pub fn show_checks() -> Result<(), Box<dyn Error>> {
    let list = Checklist::load()?;
    let mut group = "";
    for check in list.all() {
        if check.group != group {
            group = &check.group;
            println!("\n{}", group.to_uppercase());
        }
        println!(
            "  {:<22} {:<9} {}",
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
    target: &str,
    ports: &[u16],
    wish: &Wish,
) -> Result<(), Box<dyn Error>> {
    // Choices first, because a typing mistake should stop everything.
    let checklist = Checklist::load()?;
    let chosen = checklist.choose(wish)?;

    let scope = Scope::load(scope_file)?;
    let log = ActivityLog::open(data)?;
    let today = ZonedDateTime::now().date();
    let answer = scope.allow(target, Level::Look, today);
    let result = if answer.is_ok() { "allowed" } else { "refused" };
    log.record(Timestamp::now(), "scan", target, result, &[])?;
    let mut tickets = answer?.hosts;
    if tickets.is_empty() {
        return Err("this target has no hosts. AWS checks come with milestone AWS M1".into());
    }
    if !ports.is_empty() {
        tickets = tickets.into_iter().map(|t| t.only_ports(ports)).collect();
        if tickets.iter().all(|t| t.ports() == Some(&[])) {
            return Err("your scope file does not allow these ports".into());
        }
    }

    let write_log = |what: &str, place: &str| {
        log.record(Timestamp::now(), what, place, "sent", &[])
            .map_err(|e| e.to_string())
    };
    let tell = |text: &str| eprintln!("... {}", clean(text));
    let start = Instant::now();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let scan = runtime.block_on(async {
        let outside = Outside::real();
        ferrobreach_web::scan(
            target, tickets, &chosen, &checklist, &outside, &write_log, &tell,
        )
        .await
    })?;
    show(target, &scan, &checklist, start.elapsed().as_secs());
    Ok(())
}

fn show(target: &str, scan: &Scan, checklist: &Checklist, seconds: u64) {
    println!("\nFerrobreach   {}   {seconds} seconds", clean(target));
    println!(
        "Websites: {}   Requests: {}   I only looked and changed nothing.",
        scan.sites.len(),
        scan.requests
    );
    show_problems(&scan.results, checklist);
    show_not_checked(&scan.results, checklist);
    let passed = count(&scan.results, |o| matches!(o, Outcome::Passed));
    let not_needed = count(&scan.results, |o| matches!(o, Outcome::DoesNotApply(_)));
    println!("\nPASSED {passed}   DOES NOT APPLY {not_needed}");
    println!("\nThis is not proof that everything is safe. It shows only what these");
    println!("checks can see from outside.");
}

fn show_problems(results: &[CheckResult], checklist: &Checklist) {
    // The same problem in several places is one problem to understand.
    let mut problems: Vec<(&Check, Vec<&CheckResult>)> = Vec::new();
    for check in checklist.all() {
        let places: Vec<&CheckResult> = results
            .iter()
            .filter(|r| r.check == check.id && matches!(r.outcome, Outcome::Problem { .. }))
            .collect();
        if !places.is_empty() {
            problems.push((check, places));
        }
    }
    problems.sort_by_key(|(check, _)| std::cmp::Reverse(check.severity));
    if problems.is_empty() {
        println!("\nPROBLEMS 0");
        return;
    }
    let of = |s: Severity| problems.iter().filter(|(c, _)| c.severity == s).count();
    println!(
        "\nPROBLEMS {}   Critical {}   High {}   Medium {}   Low {}",
        problems.len(),
        of(Severity::Critical),
        of(Severity::High),
        of(Severity::Medium),
        of(Severity::Low)
    );
    for (check, places) in &problems {
        println!("\n{:<9} {}", check.severity.word(), check.title);
        for result in places {
            if let Outcome::Problem { saw, certainty } = &result.outcome {
                let sure = match certainty {
                    Certainty::Proven => "proven",
                    Certainty::Possible => "possible",
                };
                println!("  {}", clean(&result.place));
                println!("    {sure}: {}", clean(saw));
            }
        }
        println!("  Why: {}", check.why);
        println!("  Fix: {}", check.fix);
    }
}

fn show_not_checked(results: &[CheckResult], checklist: &Checklist) {
    // Group by reason, so that ten checks with one cause are one line.
    let mut reasons: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for check in checklist.all() {
        for result in results.iter().filter(|r| r.check == check.id) {
            if let Outcome::NotChecked(why) = &result.outcome {
                reasons
                    .entry((&result.place, why))
                    .or_default()
                    .push(check.id);
            }
        }
    }
    println!(
        "\nNOT CHECKED {}",
        count(results, |o| matches!(o, Outcome::NotChecked(_)))
    );
    for ((place, why), checks) in reasons {
        println!("  {}: {}", clean(place), clean(why));
        if why == LEFT_OUT {
            println!("    {} checks", checks.len());
        } else {
            println!("    {}", checks.join(", "));
        }
    }
}

fn count(results: &[CheckResult], is_it: fn(&Outcome) -> bool) -> usize {
    results.iter().filter(|r| is_it(&r.outcome)).count()
}
