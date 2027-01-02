//! The `ferrobreach` command.

mod init;
mod scan;

use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use ferrobreach_core::SAFETY_RULE;
use ferrobreach_core::activity::ActivityLog;
use ferrobreach_core::checklist::{Severity, Wish};
use ferrobreach_core::scope::{Level, Scope};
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
    /// The folder for the activity log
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
    /// Look at a target from outside. Attacks nothing and changes nothing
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
        Command::Init { lab } => init::run(&cli.scope, *lab),
        Command::Check { target, level } => check(&cli, target, (*level).into()),
        Command::Checks => scan::show_checks(),
        Command::Scan {
            target,
            only,
            skip,
            severity,
            ports,
        } => {
            let wish = Wish {
                only: only.clone(),
                skip: skip.clone(),
                at_least: severity.map(Severity::from),
            };
            scan::run(&cli.scope, &cli.data, target, ports, &wish)
        }
        Command::Log { last } => show_log(&cli, *last),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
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

/// Text from outside may hold hidden codes that change your terminal, or a line
/// break that fakes a second log line. Drop them all.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_codes_are_dropped() {
        assert_eq!(clean("a\u{1b}[2Jb\nc"), "a[2Jbc");
    }
}
