//! Dockerfiles and Docker Compose files.

use ferrobreach_core::keys::fixed_keys;
use ferrobreach_core::results::{Certainty, Results};
use serde_json::Value;

use crate::files::{Folder, MOST_BYTES, ending, file_name};
use crate::packages::yaml;

const ROOT: &str = "docker-root";
const PASSWORD: &str = "docker-password";
const COPY_ALL: &str = "docker-copies-all";
const DOWNLOAD: &str = "docker-download";
const NO_VERSION: &str = "docker-no-version";
const POWER: &str = "docker-power";
const OPEN_DATABASE: &str = "docker-open-database";

const IN_DOCKERFILE: [&str; 5] = [ROOT, PASSWORD, COPY_ALL, DOWNLOAD, NO_VERSION];
const IN_COMPOSE: [&str; 4] = [PASSWORD, NO_VERSION, POWER, OPEN_DATABASE];
const ALL: [&str; 7] = [
    ROOT,
    PASSWORD,
    COPY_ALL,
    DOWNLOAD,
    NO_VERSION,
    POWER,
    OPEN_DATABASE,
];

pub fn check(folder: &mut Folder, results: &mut Results) {
    if !results.wants(&ALL) {
        return;
    }
    for path in folder.files.clone() {
        let (dockerfile, compose) = (is_dockerfile(&path), is_compose(&path));
        if !dockerfile && !compose {
            continue;
        }
        let Some(text) = folder.text(&path, MOST_BYTES) else {
            continue;
        };
        let place = folder.place(&path);
        if dockerfile {
            let ignored = ignored_by(folder, &path);
            check_dockerfile(&place, &steps(&text), ignored.as_deref(), results);
            for check in IN_DOCKERFILE {
                results.passed_if_quiet(check, &place);
            }
        } else {
            match yaml(&text) {
                Ok(file) => check_compose(&place, &file, &text, results),
                Err(why) => {
                    for check in IN_COMPOSE {
                        results.not_checked(check, &place, &why);
                    }
                }
            }
            for check in IN_COMPOSE {
                results.passed_if_quiet(check, &place);
            }
        }
    }
    folder.finish(&ALL, "there are no Docker files", results);
}

pub fn is_dockerfile(path: &str) -> bool {
    let name = file_name(path);
    let named = |word: &str| name == word || name.starts_with(&format!("{word}."));
    !name.ends_with(".dockerignore")
        && (named("dockerfile") || named("containerfile") || ending(path) == "dockerfile")
}

fn is_compose(path: &str) -> bool {
    let name = file_name(path);
    matches!(ending(path).as_str(), "yml" | "yaml")
        && (name.starts_with("docker-compose") || name.starts_with("compose"))
}

/// The nearest `.dockerignore`: next to the file, or in a folder above.
fn ignored_by(folder: &mut Folder, path: &str) -> Option<String> {
    let own = format!("{path}.dockerignore");
    let mut parent = path;
    let mut wanted = vec![own];
    while let Some((above, _)) = parent.rsplit_once('/') {
        wanted.push(format!("{above}/.dockerignore"));
        parent = above;
    }
    wanted.push(".dockerignore".to_string());
    let found = wanted.into_iter().find(|w| folder.files.contains(w))?;
    folder.text(&found, MOST_BYTES)
}

/// One instruction of a Dockerfile, also when it has several lines.
#[derive(Debug, PartialEq)]
struct Step {
    line: usize,
    word: String,
    rest: String,
}

fn steps(text: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut lines = text.lines().enumerate();
    while let Some((i, line)) = lines.next() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut whole = line.to_string();
        while whole.ends_with('\\') {
            whole.pop();
            let Some((_, next)) = lines.next() else { break };
            if !next.trim_start().starts_with('#') {
                whole.push(' ');
                whole.push_str(next.trim());
            } else {
                whole.push('\\');
            }
        }
        // `RUN <<EOF`: the next lines belong to this step, until `EOF`.
        let end = whole.split("<<").nth(1).map(|rest| {
            let rest = rest.trim_start_matches(['-', '"', '\'']);
            let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
            rest.chars().take_while(|c| word(*c)).collect::<String>()
        });
        if let Some(end) = end.filter(|e| !e.is_empty()) {
            for (_, next) in lines.by_ref() {
                if next.trim() == end {
                    break;
                }
                whole.push_str(" ; ");
                whole.push_str(next.trim());
            }
        }
        let (word, rest) = whole
            .split_once(char::is_whitespace)
            .unwrap_or((&whole, ""));
        steps.push(Step {
            line: i + 1,
            word: word.to_uppercase(),
            rest: rest.trim().to_string(),
        });
    }
    steps
}

struct Stage {
    /// `FROM image AS name`
    image: String,
    name: Option<String>,
    user: Option<String>,
    line: usize,
}

fn check_dockerfile(place: &str, steps: &[Step], ignored: Option<&str>, results: &mut Results) {
    let mut stages: Vec<Stage> = Vec::new();
    let mut copies_all = None;
    for step in steps {
        let words: Vec<&str> = step
            .rest
            .split_whitespace()
            .filter(|w| !w.starts_with("--"))
            .collect();
        match step.word.as_str() {
            "FROM" => {
                let image = words.first().copied().unwrap_or("").to_string();
                let is_as = words.get(1).is_some_and(|w| w.eq_ignore_ascii_case("as"));
                let name = words.get(2).filter(|_| is_as).map(|n| n.to_lowercase());
                let older = stages.iter().find(|s| s.name == Some(image.to_lowercase()));
                let user = older.and_then(|s| s.user.clone());
                if older.is_none() && image != "scratch" && has_no_version(&image) {
                    let saw = format!("line {}: {image} has no fixed version", step.line);
                    let place = format!("{place}: {image}");
                    results.problem(NO_VERSION, &place, &saw, Certainty::Proven);
                }
                stages.push(Stage {
                    image: older.map_or(image, |s| s.image.clone()),
                    name,
                    user,
                    line: step.line,
                });
            }
            "USER" => {
                if let Some(stage) = stages.last_mut() {
                    stage.user = words.first().map(|u| u.to_string());
                }
            }
            "ENV" | "ARG" => {
                for (name, value) in pairs(&step.rest) {
                    report_password(place, step.line, &name, &value, results);
                }
            }
            "COPY" | "ADD" => {
                let from_stage = step.rest.contains("--from=");
                if !from_stage && matches!(words.first(), Some(&"." | &"./" | &"*")) {
                    copies_all = copies_all.or(Some(step.line));
                }
                let web = words.iter().find(|w| w.starts_with("http"));
                if let Some(web) = web.filter(|_| {
                    step.word == "ADD"
                        && !step.rest.contains("--checksum")
                        && !web_is_git(&step.rest)
                }) {
                    let saw = format!(
                        "line {}: it adds a file from the internet without checking it",
                        step.line
                    );
                    let web = web.split('?').next().unwrap_or(web);
                    results.problem(
                        DOWNLOAD,
                        &format!("{place}: {web}"),
                        &saw,
                        Certainty::Proven,
                    );
                }
            }
            "RUN" if runs_a_download(&step.rest) => {
                let saw = format!(
                    "line {}: it downloads a program and runs it at once, without checking it",
                    step.line
                );
                results.problem(DOWNLOAD, &format!("{place}: RUN"), &saw, Certainty::Proven);
            }
            _ => {}
        }
    }
    if let Some(last) = stages.last() {
        let user = last
            .user
            .as_deref()
            .map(|u| u.split(':').next().unwrap_or(u));
        let quiet = ["nonroot", "rootless", "unprivileged"];
        match user {
            Some("root" | "0") => {
                let saw = "the last USER is root, so the app runs as root";
                results.problem(ROOT, place, saw, Certainty::Proven);
            }
            Some(_) => {}
            None if quiet.iter().any(|q| last.image.contains(q)) => {}
            None => {
                let saw = format!(
                    "line {}: no USER after this FROM, so the app runs as root, unless {} has \
                     its own user",
                    last.line, last.image
                );
                results.problem(ROOT, place, &saw, Certainty::Possible);
            }
        }
    }
    if let Some(line) = copies_all {
        let covers = |name: &str| {
            ignored.is_some_and(|text| {
                text.lines().map(str::trim).any(|l| {
                    let l = l.trim_start_matches("**/").trim_start_matches('/');
                    l == "*" || l == "**" || l.trim_end_matches(['/', '*']) == name
                })
            })
        };
        let open: Vec<&str> = [".env", ".git"]
            .into_iter()
            .filter(|n| !covers(n))
            .collect();
        if !open.is_empty() {
            let saw = format!(
                "line {line}: it copies the whole folder, and no .dockerignore keeps out {}",
                open.join(" and ")
            );
            results.problem(COPY_ALL, place, &saw, Certainty::Possible);
        }
    }
}

fn web_is_git(rest: &str) -> bool {
    rest.contains(".git")
}

/// `A=1 B="two words"`, or the old form `A 1`.
fn pairs(text: &str) -> Vec<(String, String)> {
    let first = text.split_whitespace().next().unwrap_or("");
    if !first.contains('=') {
        let (name, value) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        return vec![(name.to_string(), value.trim().to_string())];
    }
    let mut all = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    for c in text.chars().chain([' ']) {
        match quote {
            Some(q) if c == q => quote = None,
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c.is_whitespace() => {
                if let Some((name, value)) = word.split_once('=') {
                    all.push((name.to_string(), value.to_string()));
                }
                word.clear();
            }
            _ => word.push(c),
        }
    }
    all
}

/// Does this setting hold a real password?
pub fn is_password(name: &str, value: &str) -> bool {
    let name = name.to_lowercase();
    let secret = [
        "password",
        "passwd",
        "secret",
        "token",
        "api_key",
        "apikey",
        "private_key",
        "access_key",
    ];
    let other = [
        "_file",
        "_path",
        "_url",
        "_id",
        "dummy",
        "allow_empty",
        "random",
    ];
    let value = value.trim();
    let dull = [
        "", "true", "false", "yes", "no", "none", "null", "dummy", "changeme",
    ];
    secret.iter().any(|w| name.contains(w))
        && !other.iter().any(|w| name.contains(w))
        && !dull.contains(&value.to_lowercase().as_str())
        && !value.starts_with(['$', '<', '/'])
        && !value.chars().all(|c| c.is_ascii_digit() && value.len() < 4)
}

fn report_password(place: &str, line: usize, name: &str, value: &str, results: &mut Results) {
    if is_password(name, value) || !fixed_keys(value).is_empty() {
        let saw =
            format!("line {line}: {name} has a fixed value. Everyone with the file can read it");
        results.problem(
            PASSWORD,
            &format!("{place}: {name}"),
            &saw,
            Certainty::Proven,
        );
    }
}

/// `nginx` and `nginx:latest` change without a warning.
fn has_no_version(image: &str) -> bool {
    if image.contains(['$', '@']) {
        return false;
    }
    let last = image.rsplit('/').next().unwrap_or(image);
    last.split_once(':').is_none_or(|(_, tag)| tag == "latest")
}

/// `curl https://... | sh`
fn runs_a_download(text: &str) -> bool {
    let mut parts = text.split('|').map(str::trim).peekable();
    while let Some(part) = parts.next() {
        let loads = part.contains("curl ") || part.contains("wget ");
        if let Some(next) = parts.peek().filter(|_| loads) {
            let words = next.split_whitespace();
            let program = words
                .map(|w| w.rsplit('/').next().unwrap_or(w))
                .find(|w| *w != "sudo" && !w.starts_with('-') && !w.contains('='));
            if matches!(
                program,
                Some("sh" | "bash" | "zsh" | "python" | "python3" | "node")
            ) {
                return true;
            }
        }
    }
    text.contains("bash <(curl") || text.contains("sh -c \"$(curl")
}

/// The line of the last word, when the words follow each other. 1 if unknown.
pub fn line_of(text: &str, words: &[&str]) -> usize {
    let (mut line, mut wanted) = (1, words.iter().peekable());
    for (i, now) in text.lines().enumerate() {
        while let Some(word) = wanted.peek() {
            if !now.contains(**word) {
                break;
            }
            line = i + 1;
            wanted.next();
        }
    }
    line
}

/// Doors that a database or the Docker service listens on, inside the container.
const DATABASES: [(u16, &str); 11] = [
    (5432, "PostgreSQL"),
    (3306, "MySQL"),
    (27017, "MongoDB"),
    (6379, "Redis"),
    (9200, "Elasticsearch"),
    (11211, "Memcached"),
    (1433, "SQL Server"),
    (5984, "CouchDB"),
    (9042, "Cassandra"),
    (8123, "ClickHouse"),
    (2375, "the Docker service"),
];

fn check_compose(place: &str, file: &Value, text: &str, results: &mut Results) {
    for (name, service) in file["services"].as_object().into_iter().flatten() {
        let here = format!("{place}: {name}");
        let line = |word: &str| line_of(text, &[&format!("{name}:"), word]);
        if let Some(image) = service["image"].as_str()
            && service["build"].is_null()
            && has_no_version(image)
        {
            let saw = format!("line {}: {image} has no fixed version", line(image));
            results.problem(NO_VERSION, &here, &saw, Certainty::Proven);
        }
        for (key, value) in environment(&service["environment"]) {
            report_password(&here, line(&key), &key, &value, results);
        }
        let mut powers = Vec::new();
        if service["privileged"] == true {
            powers.push(("privileged", "privileged: true"));
        }
        for (key, what) in [("network_mode", "network_mode: host"), ("pid", "pid: host")] {
            if service[key] == "host" {
                powers.push((key, what));
            }
        }
        for power in service["cap_add"].as_array().into_iter().flatten() {
            if matches!(power.as_str(), Some("ALL" | "SYS_ADMIN" | "CAP_SYS_ADMIN")) {
                powers.push(("cap_add", "cap_add with SYS_ADMIN or ALL"));
            }
        }
        for volume in service["volumes"].as_array().into_iter().flatten() {
            let source = volume["source"].as_str().or(volume.as_str()).unwrap_or("");
            let source = source.split(':').next().unwrap_or("");
            if source.ends_with("docker.sock") {
                powers.push(("docker.sock", "the Docker socket"));
            } else if source == "/" {
                powers.push(("volumes", "the whole disk of the server"));
            }
        }
        if let Some((word, _)) = powers.first() {
            let mut all: Vec<&str> = powers.iter().map(|(_, what)| *what).collect();
            all.dedup();
            let saw = format!("line {}: it gets {}", line(word), all.join(" and "));
            results.problem(POWER, &here, &saw, Certainty::Proven);
        }
        for port in service["ports"].as_array().into_iter().flatten() {
            let Some((inside, shown)) = open_port(port) else {
                continue;
            };
            if let Some((_, what)) = DATABASES.iter().find(|(number, _)| *number == inside) {
                let saw = format!(
                    "line {}: {what} is open for every network of this computer ({shown})",
                    line(&shown)
                );
                let here = format!("{here}, port {inside}");
                results.problem(OPEN_DATABASE, &here, &saw, Certainty::Proven);
            }
        }
    }
}

/// Both forms: a list with `A=1`, and a map.
fn environment(all: &Value) -> Vec<(String, String)> {
    let text = |v: &Value| match v {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        _ => String::new(),
    };
    if let Some(list) = all.as_array() {
        return list
            .iter()
            .filter_map(|v| v.as_str()?.split_once('='))
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
    }
    let map = all.as_object().into_iter().flatten();
    map.map(|(name, value)| (name.clone(), text(value)))
        .collect()
}

/// The port inside the container, when every network can reach it.
fn open_port(port: &Value) -> Option<(u16, String)> {
    let number = |v: &Value| match v {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => Some(s.clone()),
        _ => None,
    };
    if port.is_object() {
        number(&port["published"])?;
        let host = port["host_ip"].as_str().unwrap_or("0.0.0.0");
        let inside = number(&port["target"])?;
        return is_everywhere(host).then_some((inside.parse().ok()?, inside));
    }
    let shown = number(port)?;
    let plain = shown.split('/').next().unwrap_or(&shown);
    let (outside, inside) = plain.rsplit_once(':')?;
    if let Some((host, _)) = outside.rsplit_once(':')
        && !is_everywhere(host)
    {
        return None;
    }
    Some((inside.parse().ok()?, shown.clone()))
}

fn is_everywhere(host: &str) -> bool {
    matches!(host.trim_matches(['[', ']']), "" | "0.0.0.0" | "::")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_help::problems;

    fn dockerfile(text: &str, ignored: Option<&str>) -> Vec<String> {
        problems(&ALL, |results| {
            check_dockerfile("D", &steps(text), ignored, results);
        })
    }

    fn compose(text: &str) -> Vec<String> {
        let file = yaml(text).unwrap();
        problems(&ALL, |results| check_compose("C", &file, text, results))
    }

    #[test]
    fn a_weak_dockerfile() {
        let text = "FROM node\nARG API_TOKEN=abc123\nENV A=1 DB_PASSWORD=\"hunter 2\"\nRUN curl https://a.example/x | sudo -E bash -\nADD https://a.example/y /y\nCOPY . .\nUSER root\n";
        assert_eq!(
            dockerfile(text, None),
            [
                "docker-copies-all D",
                "docker-download D: RUN",
                "docker-download D: https://a.example/y",
                "docker-no-version D: node",
                "docker-password D: API_TOKEN",
                "docker-password D: DB_PASSWORD",
                "docker-root D",
            ]
        );
    }

    #[test]
    fn a_safe_dockerfile() {
        let text = "# syntax=docker/dockerfile:1\nFROM node:24.1-alpine AS build\nARG VERSION=1\nARG API_TOKEN\nRUN npm ci && \\\n  # a note\n  npm run build\nCOPY . .\nRUN <<EOF\nFROM here on it is text\nUSER root\nEOF\nFROM build\nUSER node\nFROM gcr.io/distroless/nodejs24:nonroot\nCOPY --from=build /app /app\n";
        let ignored = ".git\n.env*\nnode_modules\n";
        assert_eq!(dockerfile(text, Some(ignored)), Vec::<String>::new());
        // The user of an earlier stage counts too.
        let stage = "FROM a:1 AS base\nUSER app\nFROM base\n";
        assert_eq!(dockerfile(stage, None), Vec::<String>::new());
    }

    #[test]
    fn a_weak_compose_file() {
        let text = "services:\n  db:\n    image: postgres\n    environment:\n      POSTGRES_PASSWORD: hunter2\n    ports: [\"5432:5432\"]\n  tool:\n    image: a:1\n    privileged: true\n    volumes: [\"/var/run/docker.sock:/var/run/docker.sock\"]\n    environment: [\"API_TOKEN=abc\"]\n  cache:\n    image: redis:8\n    ports:\n      - target: 6379\n        published: 6379\n";
        assert_eq!(
            compose(text),
            [
                "docker-no-version C: db",
                "docker-open-database C: cache, port 6379",
                "docker-open-database C: db, port 5432",
                "docker-password C: db: POSTGRES_PASSWORD",
                "docker-password C: tool: API_TOKEN",
                "docker-power C: tool",
            ]
        );
    }

    #[test]
    fn a_safe_compose_file() {
        let text = "services:\n  db:\n    image: postgres:18.1\n    environment:\n      POSTGRES_PASSWORD: ${DB_PASSWORD}\n      POSTGRES_PASSWORD_FILE: /run/secrets/db\n    ports: [\"127.0.0.1:5432:5432\", \"5433\"]\n  web:\n    build: .\n    image: mine\n    ports: [\"80:80\"]\n    volumes: [\"./a:/b\"]\n";
        assert_eq!(compose(text), Vec::<String>::new());
    }

    #[test]
    fn lines_are_found() {
        let text = "a:\n  port: 1\nb:\n  port: 2\n";
        assert_eq!(line_of(text, &["b:", "port"]), 4);
        assert_eq!(line_of(text, &["nothing"]), 1);
    }
}
