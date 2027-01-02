//! `ferrobreach fix FB-012`: the fix card of one problem.

use std::error::Error;
use std::path::Path;

use anstream::println;
use ferrobreach_core::checklist::Check;
use ferrobreach_core::store::{Status, Store};

use crate::clean;
use crate::overview::{cards, in_words};
use crate::paint::{self, BOLD, GOOD, QUIET, wrap};

pub fn run(data: &Path, number: i64, with: Option<&str>) -> Result<(), Box<dyn Error>> {
    let finding = Store::open(data)?.finding(number)?;
    let Some(card) = cards()?.find(&finding.check) else {
        return Err("this version has no such check any more".into());
    };
    let wanted: Vec<_> = card
        .how
        .iter()
        .filter(|how| with.is_none_or(|w| how.with.to_lowercase().contains(&w.to_lowercase())))
        .collect();
    if wanted.is_empty() {
        let all: Vec<&str> = card.how.iter().map(|h| h.with.as_str()).collect();
        return Err(format!("there is a fix for: {}", all.join(", ")).into());
    }

    let colour = paint::of(card.severity);
    println!(
        "\n{BOLD}{}{BOLD:#}  {colour}{}{colour:#}  {BOLD}{}{BOLD:#}",
        finding.name(),
        card.severity.word(),
        card.title
    );
    println!("  {}", clean(&finding.place));
    println!("  {QUIET}{}{QUIET:#}", clean(&finding.saw));
    if finding.status != Status::Open {
        println!(
            "  {GOOD}{}{GOOD:#} on {}",
            finding.status.word(),
            in_words(&finding.last_checked)
        );
    }
    part("WHY IT MATTERS", &card.why);
    show_words(card);
    part("THE FIX", &card.fix);
    for how in wanted {
        println!("\n  {BOLD}{}{BOLD:#}", how.with);
        println!("{}", wrap(&how.step, 2));
        if let Some(code) = &how.code {
            println!();
            for line in code.trim_end().lines() {
                println!("      {line}");
            }
        }
    }
    part("WHAT MAY BREAK", &card.breaks);
    part("HOW TO UNDO IT", &card.undo);
    part("CHECK IT YOURSELF", &card.test);
    println!(
        "\nThen let the tool look again: ferrobreach verify {}",
        finding.name()
    );
    Ok(())
}

fn part(title: &str, text: &str) {
    println!("\n{BOLD}{title}{BOLD:#}\n{}", wrap(text, 2));
}

fn show_words(card: &Check) {
    for (word, meaning) in &card.words {
        println!("{QUIET}{}{QUIET:#}", wrap(&format!("{word}: {meaning}"), 2));
    }
}
