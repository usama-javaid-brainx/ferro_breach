//! Everything a person wants to know about one target. The terminal, the
//! visual screen and the reports all use this, so they always say the same.

use std::error::Error;
use std::path::Path;

use ferrobreach_core::checklist::{Check, Checklist, Severity};
use ferrobreach_core::results::Certainty;
use ferrobreach_core::store::{Finding, Line, SavedScan, Status, Store};
use jiff::Timestamp;
use jiff::tz::TimeZone;

pub struct Overview {
    pub target: String,
    pub scan: SavedScan,
    /// The worst first.
    pub open: Vec<Problem>,
    /// Repaired, or no longer there.
    pub closed: Vec<Problem>,
    pub not_checked: Vec<Reason>,
    pub passed: usize,
    pub does_not_apply: usize,
}

/// A finding together with its fix card.
#[derive(Clone)]
pub struct Problem {
    pub finding: Finding,
    pub card: &'static Check,
}

/// One reason, and all checks that did not run because of it.
pub struct Reason {
    pub place: String,
    pub why: String,
    pub checks: Vec<String>,
}

/// Did the tool see it, or must a person look?
pub fn sure(finding: &Finding) -> &'static str {
    match finding.certainty {
        Certainty::Proven => "proven",
        Certainty::Possible => "possible",
    }
}

impl Overview {
    /// Of one target, or of the one that was scanned last.
    pub fn load(data: &Path, target: Option<&str>) -> Result<Overview, Box<dyn Error>> {
        let store = Store::open(data)?;
        let Some(scan) = store.last_scan(target)? else {
            let whom = target.unwrap_or("my-lab");
            return Err(format!("there are no results yet. Run: ferrobreach scan {whom}").into());
        };
        Overview::of(&store, scan)
    }

    pub fn of(store: &Store, scan: SavedScan) -> Result<Overview, Box<dyn Error>> {
        let checklist = cards()?;
        let rest = store.rest(&scan)?;
        let (mut open, mut closed) = (Vec::new(), Vec::new());
        for finding in store.findings(&scan.target)? {
            // A check that a newer version removed has no card.
            let Some(card) = checklist.find(&finding.check) else {
                continue;
            };
            let list = match finding.status {
                Status::Open => &mut open,
                Status::Fixed | Status::Gone => &mut closed,
            };
            list.push(Problem { finding, card });
        }
        for list in [&mut open, &mut closed] {
            // The same problem in several places stays together.
            list.sort_by_key(|p| {
                let kind = checklist.all().iter().position(|c| c.id == p.card.id);
                (std::cmp::Reverse(p.card.severity), kind, p.finding.number)
            });
        }
        Ok(Overview {
            target: scan.target.clone(),
            open,
            closed,
            not_checked: group(rest.not_checked),
            passed: rest.passed.len(),
            does_not_apply: rest.does_not_apply.len(),
            scan,
        })
    }

    pub fn count(&self, severity: Severity) -> usize {
        let with = self.open.iter().filter(|p| p.card.severity == severity);
        with.count()
    }

    pub fn worst(&self) -> Option<&Problem> {
        self.open.first()
    }

    /// Open problems that the last scan did not look at again.
    pub fn older(&self) -> usize {
        let old = |p: &&Problem| p.finding.last_checked < self.scan.time;
        self.open.iter().filter(old).count()
    }
}

/// All cards, read once.
pub fn cards() -> Result<&'static Checklist, Box<dyn Error>> {
    static CARDS: std::sync::OnceLock<Checklist> = std::sync::OnceLock::new();
    if let Some(cards) = CARDS.get() {
        return Ok(cards);
    }
    let loaded = Checklist::load()?;
    Ok(CARDS.get_or_init(|| loaded))
}

fn group(lines: Vec<Line>) -> Vec<Reason> {
    let mut reasons: Vec<Reason> = Vec::new();
    for line in lines {
        let same = |r: &&mut Reason| r.place == line.place && r.why == line.why;
        match reasons.iter_mut().find(same) {
            Some(reason) => reason.checks.push(line.check),
            None => reasons.push(Reason {
                place: line.place,
                why: line.why,
                checks: vec![line.check],
            }),
        }
    }
    reasons
}

/// `2 January 2027, 14:05`, in the time zone of this computer.
pub fn in_words(time: &str) -> String {
    match time.parse::<Timestamp>() {
        Ok(time) => {
            let here = time.to_zoned_datetime(TimeZone::system());
            here.strftime("%-d %B %Y, %H:%M").to_string()
        }
        Err(_) => time.to_string(),
    }
}
