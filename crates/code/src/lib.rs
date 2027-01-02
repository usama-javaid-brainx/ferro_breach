//! Checks inside your code: secrets, packages, settings and Docker images.
//!
//! Everything is read on this computer. Code is never run, and nothing about it
//! is sent anywhere.

mod docker;
mod files;
mod git;
mod image;
pub mod lists;
mod packages;
mod secrets;
mod server;
mod versions;
mod weak;
mod workflows;

use ferrobreach_core::checklist::Checklist;
use ferrobreach_core::results::{CheckResult, Results};
use ferrobreach_core::scope::{AllowedFolder, AllowedImage};

use files::Folder;
use lists::Lists;

/// The end of a scan.
#[derive(Debug)]
pub struct Scan {
    pub results: Vec<CheckResult>,
    /// How many files the folders have.
    pub files: usize,
    /// What the tool itself could not do, such as a download. With trouble, a
    /// scan is not complete, and no gate may open.
    pub trouble: Vec<String>,
}

/// Look at all code folders and images of one target.
///
/// `known` holds the problems of earlier scans: check and place.
#[allow(clippy::too_many_arguments)]
pub fn scan(
    target: &str,
    folders: &[AllowedFolder],
    images: &[AllowedImage],
    chosen: &[&'static str],
    known: Vec<(&'static str, String)>,
    checklist: &Checklist,
    lists: &mut Lists<'_>,
    tell: &dyn Fn(&str),
) -> Scan {
    let mut results = Results::of_files(chosen).with_known(known);
    let mut files = 0;
    let mut trouble = Vec::new();
    // Only old problems of these places can close.
    let mut inside: Vec<String> = Vec::new();
    for ticket in folders {
        let mut folder = Folder::open(ticket);
        tell(&format!("{}: {} files", folder.name, folder.files.len()));
        files += folder.files.len();
        inside.push(folder.place(""));
        for (place, why) in folder.take_trouble() {
            trouble.push(format!("{place} {why}"));
            for check in checklist.of_part("code").filter(|c| c.group != "image") {
                results.not_checked(check.id, &place, &why);
            }
        }
        for part in &folder.skipped {
            for check in checklist.of_part("code").filter(|c| c.group != "image") {
                let why = "your scope file leaves it out";
                results.not_checked(check.id, &folder.place(part), why);
            }
        }
        tell(&format!("{}: secrets, also in the history", folder.name));
        secrets::check(&mut folder, &mut results);
        tell(&format!("{}: packages", folder.name));
        weak::check(&mut folder, lists, &mut results);
        tell(&format!("{}: settings", folder.name));
        docker::check(&mut folder, &mut results);
        server::check(&mut folder, &mut results);
        workflows::check(&mut folder, &mut results);
    }
    for ticket in images {
        let place = image::place_of(ticket);
        tell(&format!("{place}: reading it"));
        inside.push(place.clone());
        if let Err(why) = image::check(ticket, lists, &mut results) {
            trouble.push(format!("{place}: {why}"));
        }
    }
    if images.is_empty() {
        for check in checklist.of_part("code").filter(|c| c.group == "image") {
            let why = "your scope file names no Docker image";
            results.does_not_apply(check.id, target, why);
        }
    }
    if folders.is_empty() {
        for check in checklist.of_part("code") {
            let why = "your scope file names no code folder";
            results.does_not_apply_if_quiet(check.id, "", why);
        }
    }
    trouble.append(&mut lists.trouble);
    let here = |place: &str| {
        inside.iter().any(|start| {
            // "image a:1" is not "image a:10".
            let rest = place.strip_prefix(start.as_str());
            rest.is_some_and(|r| start.ends_with('/') || r.is_empty() || r.starts_with(": "))
        })
    };
    results.close_the_rest(here);
    Scan {
        results: results.finish(checklist.of_part("code").map(|c| c.id), target),
        files,
        trouble,
    }
}

#[cfg(test)]
mod tests_help {
    use ferrobreach_core::results::{Outcome, Results};

    /// All problems as "check place", sorted.
    pub fn problems(checks: &[&'static str], run: impl FnOnce(&mut Results)) -> Vec<String> {
        let mut results = Results::of_files(checks);
        run(&mut results);
        let list = results.finish(std::iter::empty(), "");
        let mut list: Vec<String> = list
            .into_iter()
            .filter(|r| matches!(r.outcome, Outcome::Problem { .. }))
            .map(|r| format!("{} {}", r.check, r.place))
            .collect();
        list.sort();
        list
    }
}
