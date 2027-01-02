//! Packages with known weaknesses. The ones that attackers use come first.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use ferrobreach_core::results::{Certainty, Results};

use crate::files::{Folder, MOST_LOCK_BYTES, file_name};
use crate::lists::{Advisory, Event, Lists, Rank, is_kernel};
use crate::packages::{Package, World, locks_for, names_packages, reader};
use crate::versions::{Rules, compare};

pub const ATTACKED: &str = "package-attacked";
pub const HARMFUL: &str = "package-harmful";
pub const SERIOUS: &str = "package-serious";
pub const WEAK: &str = "package-weak";
pub const ALL: [&str; 4] = [ATTACKED, HARMFUL, SERIOUS, WEAK];

/// Everything that is known about one package in one version.
#[derive(Debug, PartialEq)]
pub struct Verdict {
    /// The worst first. Entries about the same weakness are counted once.
    pub known: Vec<Known>,
    /// The lowest version that repairs everything that can be repaired.
    pub repaired_in: Option<String>,
    /// Weaknesses without any repaired version.
    pub no_repair: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Known {
    /// The CVE number, if it has one.
    pub name: String,
    pub rank: Rank,
    pub summary: String,
    pub attacked: bool,
    pub repaired_in: Option<String>,
}

pub fn check(folder: &mut Folder, lists: &mut Lists<'_>, results: &mut Results) {
    if !results.wants(&ALL) {
        return;
    }
    let mut any = false;
    for path in folder.files.clone() {
        let place = folder.place(&path);
        if let Some(read) = reader(&path) {
            any = true;
            let Some(text) = folder.text(&path, MOST_LOCK_BYTES) else {
                continue;
            };
            let found = match read(&text) {
                Ok(found) => found,
                Err(why) => {
                    not_checked(&place, &why, results);
                    continue;
                }
            };
            if let Some(why) = &found.unclear {
                not_checked(&place, why, results);
            }
            judge(&place, &found.packages, lists, results);
        } else if let Some(locks) = locks_for(&path) {
            any = true;
            if !has_lock(folder, &path, locks)
                && let Some(text) = folder.text(&path, MOST_LOCK_BYTES)
                && names_packages(&path, &text)
            {
                let why = "there is no lock file, so I don't know the exact versions";
                not_checked(&place, why, results);
            }
        }
    }
    for (place, why) in folder.take_trouble() {
        not_checked(&place, &why, results);
    }
    if !any {
        for check in ALL {
            let why = "I found no packages";
            results.does_not_apply_if_quiet(check, &folder.place(""), why);
        }
    }
}

fn not_checked(place: &str, why: &str, results: &mut Results) {
    for check in ALL {
        results.not_checked(check, place, why);
    }
}

/// Is one of these files next to this one, or in a folder above?
fn has_lock(folder: &Folder, path: &str, locks: &[&str]) -> bool {
    let above = |file: &str| {
        let parent = file.rsplit_once('/').map_or("", |(parent, _)| parent);
        parent.is_empty() || path.starts_with(&format!("{parent}/"))
    };
    let fits = |file: &&String| locks.contains(&file_name(file).as_str()) && above(file);
    folder.files.iter().any(|file| fits(&file))
}

/// The packages of one lock file, or the ones of your app in an image.
pub fn judge(place: &str, packages: &[Package], lists: &mut Lists<'_>, results: &mut Results) {
    let mut done: Vec<(&str, &str)> = Vec::new();
    for package in packages {
        // The same package can stand in a lock file many times.
        if done.contains(&(&package.name, &package.version)) {
            continue;
        }
        done.push((&package.name, &package.version));
        let verdict = match verdict(package, lists) {
            Ok(verdict) => verdict,
            Err(why) => {
                not_checked(place, &why, results);
                return;
            }
        };
        let Some(worst) = verdict.known.first() else {
            continue;
        };
        // Is it really never part of the finished app?
        let same = |p: &&Package| p.name == package.name && p.version == package.version;
        let dev = packages.iter().filter(same).all(|p| p.dev);
        let check = check_for(worst, dev);
        let place = format!("{place}: {} {}", package.name, package.version);
        let mut saw = in_words(&verdict);
        if dev {
            saw.push_str(". Only used while developing");
        }
        results.problem(check, &place, &saw, Certainty::Proven);
    }
    for check in ALL {
        results.passed_if_quiet(check, place);
    }
}

fn check_for(worst: &Known, dev: bool) -> &'static str {
    match worst.rank {
        Rank::Harmful => HARMFUL,
        _ if worst.attacked => ATTACKED,
        Rank::High | Rank::Critical if !dev => SERIOUS,
        _ => WEAK,
    }
}

pub fn in_words(verdict: &Verdict) -> String {
    let Some(worst) = verdict.known.first() else {
        return String::new();
    };
    if worst.rank == Rank::Harmful {
        return format!(
            "{}: this package was made to attack the people who install it",
            worst.name
        );
    }
    let summary = if worst.summary.is_empty() {
        String::new()
    } else {
        format!(", {}", worst.summary)
    };
    let mut text = match verdict.known.len() {
        1 => format!(
            "1 known weakness: {} ({}){summary}",
            worst.name,
            worst.rank.word()
        ),
        many => format!(
            "{many} known weaknesses. The worst is {} ({}){summary}",
            worst.name,
            worst.rank.word()
        ),
    };
    if worst.attacked {
        text.push_str(". It is used in real attacks");
    }
    match (&verdict.repaired_in, verdict.no_repair) {
        (Some(version), 0) => text.push_str(&format!(". Repaired in {version}")),
        (Some(version), n) => {
            text.push_str(&format!(
                ". Repaired in {version}, but {n} have no repair yet"
            ));
        }
        (None, _) => text.push_str(". There is no repaired version yet"),
    }
    text
}

pub fn verdict(package: &Package, lists: &mut Lists<'_>) -> Result<Verdict, String> {
    let rules = package.world.rules();
    let all = lists.about(&package.world, &package.name)?;
    let hits: Vec<&Advisory> = all
        .iter()
        .filter(|a| hits(rules, a, &package.version))
        .collect();
    if hits.is_empty() {
        return Ok(Verdict {
            known: Vec::new(),
            repaired_in: None,
            no_repair: 0,
        });
    }
    // Without the CISA list the order would be wrong, so this is an error.
    let attacked = lists.attacked()?;
    // Entries that share a name are about the same weakness.
    let mut groups: Vec<Vec<&Advisory>> = Vec::new();
    for hit in hits {
        let names =
            |a: &Advisory| -> Vec<String> { a.aliases.iter().chain([&a.id]).cloned().collect() };
        let mine = names(hit);
        let related = |group: &Vec<&Advisory>| {
            group
                .iter()
                .any(|a| names(a).iter().any(|n| mine.contains(n)))
        };
        let (same, mut other): (Vec<_>, Vec<_>) = groups.into_iter().partition(related);
        let mut joined: Vec<&Advisory> = same.into_iter().flatten().collect();
        joined.push(hit);
        other.push(joined);
        groups = other;
    }
    let mut known: BTreeMap<String, Known> = BTreeMap::new();
    for group in &groups {
        let names = || group.iter().flat_map(|a| a.aliases.iter().chain([&a.id]));
        let name = names()
            .find(|n| n.starts_with("CVE-"))
            .or_else(|| names().find(|n| n.starts_with("GHSA-")))
            .unwrap_or(&group[0].id);
        let repairs: Vec<String> = group
            .iter()
            .filter_map(|a| repaired_in(rules, a, &package.version))
            .collect();
        let one = Known {
            name: name.clone(),
            rank: group.iter().map(|a| a.rank).max().unwrap_or(Rank::Unknown),
            summary: group
                .iter()
                .map(|a| a.summary.trim_end_matches('.').to_string())
                .find(|s| !s.is_empty())
                .unwrap_or_default(),
            attacked: names().any(|n| attacked.contains(n)),
            repaired_in: repairs.into_iter().max_by(|a, b| compare(rules, a, b)),
        };
        known.insert(name.clone(), one);
    }
    let mut known: Vec<Known> = known.into_values().collect();
    let harmful = |k: &Known| k.rank == Rank::Harmful;
    known.sort_by_key(|k| std::cmp::Reverse((harmful(k), k.attacked, k.rank)));
    let repairs = known.iter().filter_map(|k| k.repaired_in.clone());
    Ok(Verdict {
        repaired_in: repairs.max_by(|a, b| compare(rules, a, b)),
        no_repair: known.iter().filter(|k| k.repaired_in.is_none()).count(),
        known,
    })
}

/// Does this entry speak about this version? The steps of the OSV document:
/// <https://ossf.github.io/osv-schema/#evaluation>.
fn hits(rules: Rules, advisory: &Advisory, version: &str) -> bool {
    advisory.versions.iter().any(|v| v == version)
        || advisory.ranges.iter().any(|r| is_inside(rules, r, version))
}

fn is_inside(rules: Rules, range: &[Event], version: &str) -> bool {
    let mut events: Vec<&Event> = range.iter().collect();
    events.sort_by(|a, b| order(rules, a, b));
    let mut inside = false;
    for event in events {
        match event {
            Event::Introduced(from) => {
                inside |= from == "0" || compare(rules, version, from).is_ge();
            }
            Event::Fixed(at) => inside &= compare(rules, version, at).is_lt(),
            Event::LastAffected(last) => inside &= compare(rules, version, last).is_le(),
        }
    }
    inside
}

fn order(rules: Rules, a: &Event, b: &Event) -> Ordering {
    let version = |e: &Event| match e {
        Event::Introduced(v) | Event::Fixed(v) | Event::LastAffected(v) => v.clone(),
    };
    let (x, y) = (version(a), version(b));
    match (x == "0", y == "0") {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => compare(rules, &x, &y),
    }
}

/// The next repaired version after this one.
fn repaired_in(rules: Rules, advisory: &Advisory, version: &str) -> Option<String> {
    let inside = advisory
        .ranges
        .iter()
        .filter(|r| is_inside(rules, r, version));
    let later = inside.flatten().filter_map(|event| match event {
        Event::Fixed(at) if compare(rules, at, version).is_gt() => Some(at.clone()),
        _ => None,
    });
    later.min_by(|a, b| compare(rules, a, b))
}

/// The system packages of a Docker image.
pub fn judge_system(
    place: &str,
    packages: &[Package],
    lists: &mut Lists<'_>,
    results: &mut Results,
) {
    const CHECKS: [&str; 4] = [
        ATTACKED,
        "image-package",
        "image-package-weak",
        "image-no-repair",
    ];
    let mut no_repair = Vec::new();
    for package in packages.iter().filter(|p| !is_kernel(&p.name)) {
        let verdict = match verdict(package, lists) {
            Ok(verdict) => verdict,
            Err(why) => {
                for check in CHECKS {
                    results.not_checked(check, place, &why);
                }
                return;
            }
        };
        let Some(worst) = verdict.known.iter().find(|k| k.repaired_in.is_some()) else {
            if !verdict.known.is_empty() {
                no_repair.push(package.name.as_str());
            }
            continue;
        };
        let check = match worst.rank {
            _ if worst.attacked => ATTACKED,
            Rank::High | Rank::Critical => "image-package",
            _ => "image-package-weak",
        };
        let place = format!("{place}: {} {}", package.name, package.version);
        let only_repaired = Verdict {
            known: verdict
                .known
                .iter()
                .filter(|k| k.repaired_in.is_some())
                .cloned()
                .collect(),
            repaired_in: verdict.repaired_in.clone(),
            no_repair: 0,
        };
        results.problem(check, &place, &in_words(&only_repaired), Certainty::Proven);
    }
    if !no_repair.is_empty() {
        let shown = no_repair.iter().take(8).copied().collect::<Vec<_>>();
        let more = no_repair.len() - shown.len();
        let rest = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        let saw = format!(
            "{} known weaknesses without a repaired version: {}{rest}",
            match no_repair.len() {
                1 => "1 system package has".to_string(),
                many => format!("{many} system packages have"),
            },
            shown.join(", ")
        );
        results.problem("image-no-repair", place, &saw, Certainty::Proven);
    }
    for check in CHECKS {
        results.passed_if_quiet(check, place);
    }
}

/// Which worlds does this tool know for a Linux system?
pub fn system_world(about: &str) -> Result<World, String> {
    let word = |name: &str| {
        about.lines().find_map(|line| {
            let value = line.strip_prefix(name)?.strip_prefix('=')?;
            Some(value.trim().trim_matches(['"', '\'']).to_string())
        })
    };
    let id = word("ID").unwrap_or_default();
    let version = word("VERSION_ID").unwrap_or_default();
    let mut numbers = version.split('.');
    let (first, second) = (numbers.next().unwrap_or(""), numbers.next().unwrap_or(""));
    match id.as_str() {
        "debian" if !first.is_empty() => Ok(World::Debian(first.to_string())),
        // Long support: April of every even year.
        "ubuntu" if second == "04" && first.parse::<u32>().is_ok_and(|y| y % 2 == 0) => {
            Ok(World::Ubuntu(format!("{version}:LTS")))
        }
        "ubuntu" if !second.is_empty() => Ok(World::Ubuntu(version)),
        "alpine" if !second.is_empty() => Ok(World::Alpine(format!("v{first}.{second}"))),
        "" => Err("I don't see which Linux system it uses".to_string()),
        other => Err(format!(
            "I know the weaknesses of Debian, Ubuntu and Alpine, but not of {other} {version}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(text: &str) -> Vec<Event> {
        text.split(' ')
            .map(|e| match e.split_at(1) {
                ("+", v) => Event::Introduced(v.to_string()),
                ("-", v) => Event::Fixed(v.to_string()),
                (_, v) => Event::LastAffected(v.to_string()),
            })
            .collect()
    }

    #[test]
    fn versions_inside_a_range_are_hit() {
        let range = events("+0 -1.2.3 +2.0.0 =2.1.0");
        for (version, hit) in [
            ("1.0.0", true),
            ("1.2.3", false),
            ("1.9.0", false),
            ("2.0.0", true),
            ("2.1.0", true),
            ("2.1.1", false),
        ] {
            assert_eq!(is_inside(Rules::Semver, &range, version), hit, "{version}");
        }
        // The order in the list does not matter.
        assert!(!is_inside(Rules::Semver, &events("-1.2.3 +0"), "1.2.3"));
    }

    #[test]
    fn linux_systems_are_recognised() {
        let read = |text: &str| system_world(text).map(|w| w.name());
        assert_eq!(
            read("ID=debian\nVERSION_ID=\"12\""),
            Ok("Debian:12".to_string())
        );
        assert_eq!(
            read("ID=ubuntu\nVERSION_ID=\"24.04\""),
            Ok("Ubuntu:24.04:LTS".to_string())
        );
        assert_eq!(
            read("ID=ubuntu\nVERSION_ID=\"25.10\""),
            Ok("Ubuntu:25.10".to_string())
        );
        assert_eq!(
            read("ID=alpine\nVERSION_ID=3.22.1"),
            Ok("Alpine:v3.22".to_string())
        );
        assert!(read("ID=fedora\nVERSION_ID=43").is_err());
        assert!(read("").is_err());
    }
}
