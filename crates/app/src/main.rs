//! The `ferrobreach` command.

mod fix;
mod init;
mod overview;
mod paint;
mod report;
mod scan;
mod view;

use std::error::Error;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use ferrobreach_core::SAFETY_RULE;
use ferrobreach_core::activity::ActivityLog;
use ferrobreach_core::checklist::{Severity, Wish};
use ferrobreach_core::scope::{Level, Scope};
use ferrobreach_core::store::Store;
use jiff::{Timestamp, ZonedDateTime};

#[derive(Parser)]
#[command(
    name = "ferrobreach",
    version,
    about = "Finds weaknesses in your own apps and shows how to fix them.",
    after_help = SAFETY_RULE
)]
struct Cli {
    /// Your permission file
    #[arg(long, default_value = "scope.toml", global = true)]
    scope: PathBuf,
    /// The folder for the activity log and the results
    #[arg(long, default_value = ".ferrobreach", global = true)]
    data: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create scope.toml
    Init {
        /// Ask nothing and allow only the practice lab on this computer
        #[arg(long)]
        lab: bool,
    },
    /// Ask the scope gate if a target may be tested
    Check {
        /// A target name, a host or an AWS account number
        target: String,
        /// How far you want to go
        #[arg(long, value_enum, default_value = "look")]
        level: LevelChoice,
    },
    /// List every check
    Checks,
    /// Look at a target: its website, its code and its Docker images.
    /// Attacks nothing and changes nothing
    Scan {
        /// A target name or a host from your scope file
        target: String,
        /// Run only these checks or groups, such as: cookies,private-file
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// Leave out these checks or groups
        #[arg(long, value_delimiter = ',')]
        skip: Vec<String>,
        /// Run only checks that are at least this bad
        #[arg(long, value_enum)]
        severity: Option<SeverityChoice>,
        /// Look only at these ports, such as: 443,8080
        #[arg(long, value_delimiter = ',')]
        ports: Vec<u16>,
        /// Don't download the lists of weak packages. Use the saved ones
        #[arg(long)]
        offline: bool,
        /// For a build server: end with an error when a problem is new and at
        /// least this bad, or when something could not be checked
        #[arg(long, value_enum)]
        fail_on: Option<SeverityChoice>,
    },
    /// See the saved results in a visual screen
    View {
        /// A target name. Without it, the one you scanned last
        target: Option<String>,
    },
    /// Show how to fix one problem, such as FB-012
    Fix {
        #[arg(value_parser = finding_number)]
        problem: i64,
        /// Only for one technology, such as nginx or rails
        #[arg(long = "for")]
        with: Option<String>,
    },
    /// Check one problem again after you fixed it
    Verify {
        #[arg(value_parser = finding_number)]
        problem: i64,
    },
    /// Write the saved results to a file
    Report {
        /// A target name. Without it, the one you scanned last
        target: Option<String>,
        #[arg(long, value_enum, default_value = "html")]
        format: report::Format,
        /// Show what was repaired, and when it was checked again
        #[arg(long, conflicts_with = "format")]
        repaired: bool,
        /// Open it in the browser
        #[arg(long)]
        open: bool,
        /// Where to write it. An existing file is never replaced
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Delete all saved results of a target
    Delete {
        target: String,
        /// Do not ask first
        #[arg(long)]
        yes: bool,
    },
    /// Show what Ferrobreach did, newest first
    Log {
        /// How many lines to show
        #[arg(long, default_value_t = 20)]
        last: u32,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum LevelChoice {
    /// Only look
    Look,
    /// Also send test attacks
    Active,
    /// Also change settings
    Fix,
}

#[derive(Clone, Copy, ValueEnum)]
enum SeverityChoice {
    Low,
    Medium,
    High,
    Critical,
}

impl From<SeverityChoice> for Severity {
    fn from(choice: SeverityChoice) -> Severity {
        match choice {
            SeverityChoice::Low => Severity::Low,
            SeverityChoice::Medium => Severity::Medium,
            SeverityChoice::High => Severity::High,
            SeverityChoice::Critical => Severity::Critical,
        }
    }
}

impl From<LevelChoice> for Level {
    fn from(choice: LevelChoice) -> Level {
        match choice {
            LevelChoice::Look => Level::Look,
            LevelChoice::Active => Level::Active,
            LevelChoice::Fix => Level::Fix,
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let done = match &cli.command {
        Command::Verify { problem } => {
            return finish(scan::verify(&cli.scope, &cli.data, *problem));
        }
        Command::Scan {
            target,
            only,
            skip,
            severity,
            ports,
            offline,
            fail_on,
        } => {
            let wish = Wish {
                only: only.clone(),
                skip: skip.clone(),
                at_least: severity.map(Severity::from),
            };
            let how = scan::How {
                ports,
                wish: &wish,
                offline: *offline,
                fail_on: fail_on.map(Severity::from),
            };
            return finish(scan::run(&cli.scope, &cli.data, target, &how));
        }
        Command::Init { lab } => init::run(&cli.scope, *lab),
        Command::Check { target, level } => check(&cli, target, (*level).into()),
        Command::Checks => scan::show_checks(),
        Command::View { target } => view::run(&cli.data, target.as_deref()),
        Command::Fix { problem, with } => fix::run(&cli.data, *problem, with.as_deref()),
        Command::Report {
            target,
            format,
            repaired,
            open,
            output,
        } => {
            let kind = if *repaired {
                report::Kind::Repaired
            } else {
                report::Kind::Results(*format)
            };
            report::run(&cli.data, target.as_deref(), kind, output.as_deref(), *open)
        }
        Command::Delete { target, yes } => delete(&cli, target, *yes),
        Command::Log { last } => show_log(&cli, *last),
    };
    finish(done.map(|()| ExitCode::SUCCESS))
}

fn finish(done: Result<ExitCode, Box<dyn Error>>) -> ExitCode {
    match done {
        Ok(code) => code,
        Err(error) => {
            // Errors may have several lines, for example a mistake in scope.toml.
            let lines: Vec<String> = error.to_string().lines().map(clean).collect();
            eprintln!("Stopped: {}", lines.join("\n"));
            ExitCode::FAILURE
        }
    }
}

fn check(cli: &Cli, target: &str, level: Level) -> Result<(), Box<dyn Error>> {
    let scope = Scope::load(&cli.scope)?;
    let log = ActivityLog::open(&cli.data)?;
    let answer = scope.allow(target, level, ZonedDateTime::now().date());
    let result = if answer.is_ok() { "allowed" } else { "refused" };
    let level_text = level.to_string();
    log.record(
        Timestamp::now(),
        "scope check",
        target,
        result,
        &[("level", &level_text)],
    )?;
    let tickets = answer?;

    println!("Allowed: {target} (level: {level})");
    for host in &tickets.hosts {
        println!("  host         {}", host.name());
    }
    for folder in &tickets.folders {
        println!(
            "  code         {}",
            clean(&folder.path().display().to_string())
        );
    }
    for image in &tickets.images {
        println!("  image        {}", image.name());
    }
    for account in &tickets.accounts {
        println!("  AWS account  {}", account.number());
    }
    println!(
        "Permission from {} until {}",
        clean(scope.owner()),
        scope.expires()
    );
    Ok(())
}

fn show_log(cli: &Cli, last: u32) -> Result<(), Box<dyn Error>> {
    let entries = ActivityLog::open(&cli.data)?.latest(last)?;
    if entries.is_empty() {
        println!("Nothing yet. Try: ferrobreach check my-lab");
    }
    for e in entries {
        println!(
            "{}  {:<12} {:<8} {}  {}",
            e.time,
            e.action,
            e.result,
            clean(&e.target),
            clean(&e.details)
        );
    }
    Ok(())
}

/// `FB-012`, `fb-12` and `12` all mean the same problem.
fn finding_number(text: &str) -> Result<i64, String> {
    let digits = text.to_ascii_uppercase();
    let digits = digits.strip_prefix("FB-").unwrap_or(&digits);
    match digits.parse() {
        Ok(number) if number > 0 => Ok(number),
        _ => Err("write a number such as FB-012".to_string()),
    }
}

fn delete(cli: &Cli, target: &str, yes: bool) -> Result<(), Box<dyn Error>> {
    let mut store = Store::open(&cli.data)?;
    if store.last_scan(Some(target))?.is_none() {
        return Err(format!("there are no saved results of {target}").into());
    }
    if !yes {
        print!("Delete all saved results of {target}? They can't come back. Type yes: ");
        std::io::stdout().flush()?;
        let mut answer = String::new();
        std::io::stdin().read_line(&mut answer)?;
        if answer.trim() != "yes" {
            println!("Nothing was deleted.");
            return Ok(());
        }
    }
    let count = store.delete(target)?;
    ActivityLog::open(&cli.data)?.record(Timestamp::now(), "delete", target, "done", &[])?;
    println!("Deleted {count} problems of {target}. Reports that you made are still there.");
    Ok(())
}

/// Text from outside may hold hidden codes that change your terminal, or a line
/// break that fakes a second log line. Drop them all.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() && !turns_text_around(*c))
        .collect()
}

/// Invisible signs that change the reading direction. With them, a false
/// address can look like a real one.
fn turns_text_around(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests_help {
    use ferrobreach_core::results::{Certainty, CheckResult, Outcome};
    use ferrobreach_core::store::{Kind, Store};

    use crate::overview::Overview;

    /// Two open problems and a repaired one, with text from a hostile site.
    pub fn overview() -> Overview {
        let folder = tempfile::tempdir().unwrap();
        let mut store = Store::open(folder.path()).unwrap();
        let result = |check, place: &str, outcome| CheckResult {
            check,
            place: place.to_string(),
            outcome,
        };
        let problem = || Outcome::Problem {
            saw: "<img src=x onerror=alert(1)>\u{1b}[2J".to_string(),
            certainty: Certainty::Proven,
        };
        let file = "http://a.example/.env";
        let mut results = vec![
            result("private-file", file, problem()),
            result("redis-no-password", "a.example:6379", problem()),
            result("version-shown", "http://a.example/", problem()),
            result("old-tls", "a.example", Outcome::NotChecked("<img>".into())),
        ];
        for day in [1, 2] {
            let now = format!("2027-01-0{day}T12:00:00Z").parse().unwrap();
            store.save("lab", now, Kind::Scan, 9, &results).unwrap();
            results[2].outcome = Outcome::Passed;
        }
        Overview::load(folder.path(), None).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_problem_number_can_be_written_in_three_ways() {
        for text in ["FB-012", "fb-12", "12"] {
            assert_eq!(finding_number(text), Ok(12));
        }
        for bad in ["", "FB-", "0", "-3", "FB-x"] {
            assert!(finding_number(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn hidden_codes_are_dropped() {
        assert_eq!(clean("a\u{1b}[2Jb\nc"), "a[2Jbc");
        assert_eq!(clean("moc\u{202e}.evil"), "moc.evil");
    }
}
