//! GitHub workflow files. They often hold the keys to everything else.

use ferrobreach_core::results::{Certainty, Results};
use serde_json::Value;

use crate::docker::line_of;
use crate::files::{Folder, MOST_BYTES, ending, file_name};
use crate::packages::yaml;

const STRANGER_CODE: &str = "workflow-stranger-code";
const INJECTION: &str = "workflow-injection";
const NOT_FIXED: &str = "workflow-not-fixed";
const RIGHTS: &str = "workflow-rights";
const ALL: [&str; 4] = [STRANGER_CODE, INJECTION, NOT_FIXED, RIGHTS];

/// Text that a stranger can write. See
/// <https://docs.github.com/en/actions/concepts/security/script-injections>.
const STRANGER_TEXT: [&str; 18] = [
    "github.event.issue.title",
    "github.event.issue.body",
    "github.event.pull_request.title",
    "github.event.pull_request.body",
    "github.event.pull_request.head.ref",
    "github.event.pull_request.head.label",
    "github.event.pull_request.head.repo.default_branch",
    "github.event.comment.body",
    "github.event.review.body",
    "github.event.review_comment.body",
    "github.event.discussion.title",
    "github.event.discussion.body",
    "github.event.head_commit.message",
    "github.event.head_commit.author.",
    "github.event.workflow_run.head_branch",
    "github.event.workflow_run.display_title",
    "github.event.commits",
    "github.head_ref",
];

pub fn check(folder: &mut Folder, results: &mut Results) {
    if !results.wants(&ALL) {
        return;
    }
    for path in folder.files.clone() {
        let yaml_file = matches!(ending(&path).as_str(), "yml" | "yaml");
        let action = matches!(file_name(&path).as_str(), "action.yml" | "action.yaml");
        if !(yaml_file && path.starts_with(".github/workflows/") || action) {
            continue;
        }
        let Some(text) = folder.text(&path, MOST_BYTES) else {
            continue;
        };
        let place = folder.place(&path);
        match yaml(&text) {
            Ok(file) => check_file(&place, &file, &text, results),
            Err(why) => {
                for check in ALL {
                    results.not_checked(check, &place, &why);
                }
            }
        }
        for check in ALL {
            results.passed_if_quiet(check, &place);
        }
    }
    folder.finish(&ALL, "there are no GitHub workflow files", results);
}

fn check_file(place: &str, file: &Value, text: &str, results: &mut Results) {
    // Old YAML reads the word `on` as "true".
    let on = if file["on"].is_null() {
        &file["true"]
    } else {
        &file["on"]
    };
    let has_trigger = |name: &str| match on {
        Value::String(one) => one == name,
        Value::Array(list) => list.iter().any(|t| t == name),
        Value::Object(map) => map.contains_key(name),
        _ => false,
    };
    // These run with your keys, also when a stranger starts them.
    let strong: Vec<&str> = ["pull_request_target", "workflow_run", "issue_comment"]
        .into_iter()
        .filter(|name| has_trigger(name))
        .collect();

    let jobs = file["jobs"].as_object();
    for (name, job) in jobs.into_iter().flatten() {
        check_action(place, &job["uses"], text, results);
        check_steps(
            place,
            &format!("job {name}"),
            &job["steps"],
            &strong,
            text,
            results,
        );
    }
    check_steps(
        place,
        "action",
        &file["runs"]["steps"],
        &strong,
        text,
        results,
    );

    let Some(jobs) = jobs else { return };
    let all_rights = |v: &Value| *v == "write-all";
    if all_rights(&file["permissions"]) || jobs.values().any(|j| all_rights(&j["permissions"])) {
        let line = line_of(text, &["write-all"]);
        let saw = format!("line {line}: write-all lets every step change the whole project");
        results.problem(RIGHTS, place, &saw, Certainty::Proven);
    } else if file["permissions"].is_null() && jobs.values().any(|j| j["permissions"].is_null()) {
        let saw = "it has no permissions line, so the settings on GitHub decide, and they may \
                   allow changes";
        results.problem(RIGHTS, place, saw, Certainty::Possible);
    }
}

fn check_steps(
    place: &str,
    what: &str,
    steps: &Value,
    strong: &[&str],
    text: &str,
    results: &mut Results,
) {
    for step in steps.as_array().into_iter().flatten() {
        check_action(place, &step["uses"], text, results);
        let uses = step["uses"].as_str().unwrap_or("");
        let script = match step["run"].as_str() {
            Some(run) => run,
            None if uses.starts_with("actions/github-script@") => {
                step["with"]["script"].as_str().unwrap_or("")
            }
            None => "",
        };
        for word in stranger_text(script) {
            let line = line_of(text, &[word]);
            let saw = format!(
                "line {line}: {word} goes into the script as it is. A stranger can write commands there"
            );
            let here = format!("{place}: {what}, {word}");
            results.problem(INJECTION, &here, &saw, Certainty::Proven);
        }
        if let Some(trigger) = strong.first()
            && let Some((word, certainty)) = gets_stranger_code(step, uses, script, trigger)
        {
            let line = line_of(text, &[&word]);
            let saw = format!(
                "line {line}: it starts with {trigger}, which has your keys, and it fetches code \
                 from a stranger"
            );
            let here = format!("{place}: {what}");
            results.problem(STRANGER_CODE, &here, &saw, certainty);
        }
    }
}

/// The stranger's words inside `${{ }}`.
fn stranger_text(script: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    for part in script.split("${{").skip(1) {
        let inside = part.split("}}").next().unwrap_or(part);
        for word in STRANGER_TEXT {
            if inside.contains(word) && !found.contains(&word) {
                found.push(word);
            }
        }
    }
    found
}

/// Does this step fetch the code of a pull request?
fn gets_stranger_code(
    step: &Value,
    uses: &str,
    script: &str,
    trigger: &str,
) -> Option<(String, Certainty)> {
    for command in ["gh pr checkout", "refs/pull/", "pull/${{"] {
        if script.contains(command) && (script.contains("git ") || script.contains("gh ")) {
            return Some((command.to_string(), Certainty::Proven));
        }
    }
    let version = uses.strip_prefix("actions/checkout@")?;
    let with = &step["with"];
    let wanted = [&with["ref"], &with["repository"]];
    let strange = [
        "pull_request.head",
        "head_ref",
        "refs/pull/",
        "workflow_run.head_",
    ];
    let wanted = wanted
        .iter()
        .filter_map(|v| v.as_str())
        .find(|v| strange.iter().any(|s| v.contains(s)))?;
    let word = wanted.to_string();
    if with["allow-unsafe-pr-checkout"] == true || with["allow-unsafe-pr-checkout"] == "true" {
        return Some((word, Certainty::Proven));
    }
    // Since 2026, GitHub's own checkout refuses this, in version 7 and in the
    // moving names v2 to v6. It does not protect issue_comment.
    let major = version.trim_start_matches('v').parse::<u32>().ok();
    if major.is_some_and(|m| m >= 2) && trigger != "issue_comment" {
        return None;
    }
    Some((word, Certainty::Possible))
}

/// Is an action from someone else fixed to one exact version?
fn check_action(place: &str, uses: &Value, text: &str, results: &mut Results) {
    let Some(uses) = uses.as_str() else { return };
    // Your own files, and the actions that GitHub itself writes.
    if ["./", "actions/", "github/"]
        .iter()
        .any(|own| uses.starts_with(own))
    {
        return;
    }
    let fixed = match uses.split_once('@') {
        Some((_, version)) => {
            version.starts_with("sha256:")
                || version.len() == 40 && version.chars().all(|c| c.is_ascii_hexdigit())
        }
        None => false,
    };
    if !fixed {
        let line = line_of(text, &[uses]);
        let saw = format!("line {line}: its owner can change what {uses} does, at any time");
        results.problem(
            NOT_FIXED,
            &format!("{place}: {uses}"),
            &saw,
            Certainty::Proven,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_help::problems;

    fn look(text: &str) -> Vec<String> {
        let file = yaml(text).unwrap();
        problems(&ALL, |results| check_file("W", &file, text, results))
    }

    #[test]
    fn a_weak_workflow() {
        let text = "on:\n  pull_request_target:\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@v6\n        with:\n          ref: ${{ github.event.pull_request.head.sha }}\n          allow-unsafe-pr-checkout: true\n      - uses: some/action@v1\n      - run: echo \"${{ github.event.pull_request.title }}\"\n";
        assert_eq!(
            look(text),
            [
                "workflow-injection W: job a, github.event.pull_request.title",
                "workflow-not-fixed W: some/action@v1",
                "workflow-rights W",
                "workflow-stranger-code W: job a",
            ]
        );
        let text = "on: [issue_comment]\npermissions: write-all\njobs:\n  a:\n    steps:\n      - run: gh pr checkout 1\n";
        assert_eq!(
            look(text),
            ["workflow-rights W", "workflow-stranger-code W: job a"]
        );
    }

    #[test]
    fn a_safe_workflow() {
        let sha = "a".repeat(40);
        let text = format!(
            "on: pull_request\npermissions:\n  contents: read\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@v7\n        with:\n          ref: ${{{{ github.event.pull_request.head.sha }}}}\n      - uses: some/action@{sha}\n      - uses: ./mine\n      - env:\n          TITLE: ${{{{ github.event.pull_request.title }}}}\n        run: echo \"$TITLE ${{{{ github.sha }}}}\"\n"
        );
        assert_eq!(look(&text), Vec::<String>::new());
    }

    #[test]
    fn the_new_checkout_already_refuses_strangers() {
        let text = |version: &str| {
            format!(
                "on: pull_request_target\npermissions: {{}}\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@{version}\n        with:\n          ref: ${{{{ github.event.pull_request.head.sha }}}}\n"
            )
        };
        assert!(look(&text("v7")).is_empty());
        // An exact version may be older than that protection.
        assert_eq!(look(&text(&"b".repeat(40))).len(), 1);
    }
}
