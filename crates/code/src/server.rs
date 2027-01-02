//! Settings files of the web servers Nginx and Apache.

use ferrobreach_core::results::{Certainty, Results};

use crate::files::{Folder, MOST_BYTES, ending, file_name};

const LIST: &str = "server-folder-list";
const OLD_TLS: &str = "server-old-tls";
const ESCAPE: &str = "nginx-path-escape";
const LOST: &str = "nginx-header-lost";
const STATUS: &str = "server-status-open";

const IN_NGINX: [&str; 5] = [LIST, OLD_TLS, ESCAPE, LOST, STATUS];
const IN_APACHE: [&str; 3] = [LIST, OLD_TLS, STATUS];

pub fn check(folder: &mut Folder, results: &mut Results) {
    if !results.wants(&IN_NGINX) {
        return;
    }
    for path in folder.files.clone() {
        if !may_be_server_file(&path) {
            continue;
        }
        let Some(text) = folder.text(&path, MOST_BYTES) else {
            continue;
        };
        let place = folder.place(&path);
        if is_apache(&path, &text) {
            check_apache(&place, &text, results);
            for check in IN_APACHE {
                results.passed_if_quiet(check, &place);
            }
        } else if is_nginx(&text) {
            match parse(&text) {
                Ok(blocks) => check_nginx(&place, &blocks, results),
                Err(why) => {
                    for check in IN_NGINX {
                        results.not_checked(check, &place, &why);
                    }
                }
            }
            for check in IN_NGINX {
                results.passed_if_quiet(check, &place);
            }
        }
    }
    folder.finish(&IN_NGINX, "there are no Nginx or Apache files", results);
}

fn may_be_server_file(path: &str) -> bool {
    let name = file_name(path);
    let path = path.to_lowercase();
    name == ".htaccess"
        || matches!(ending(&path).as_str(), "conf" | "template" | "vhost")
        || path.contains("nginx/")
        || path.contains("sites-")
        || path.contains("apache")
}

fn is_apache(path: &str, text: &str) -> bool {
    let sections = ["<virtualhost", "<directory", "<location", "<ifmodule"];
    file_name(path) == ".htaccess" || {
        let text = text.to_lowercase();
        sections.iter().any(|s| text.contains(s))
    }
}

fn is_nginx(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim();
        let opens = |word: &str| line.starts_with(word) && line.ends_with('{');
        opens("server") || opens("location") || opens("http") || line.starts_with("server {")
    })
}

/// One line of an Nginx file, with everything inside its `{ }`.
#[derive(Debug, Default)]
struct Block {
    line: usize,
    name: String,
    words: Vec<String>,
    inside: Vec<Block>,
}

fn parse(text: &str) -> Result<Vec<Block>, String> {
    /// The blocks that are still open, the outer one first.
    fn close(open: &mut Vec<Block>) -> Result<(), String> {
        let done = open.pop().ok_or("there is a } too many")?;
        open.last_mut()
            .ok_or("there is a } too many")?
            .inside
            .push(done);
        Ok(())
    }
    let mut open = vec![Block::default()];
    let (mut words, mut word): (Vec<String>, String) = (Vec::new(), String::new());
    let (mut line, mut first) = (1, 1);
    let mut signs = text.chars().peekable();
    while let Some(c) = signs.next() {
        if c == '\n' {
            line += 1;
        }
        let ends = c.is_whitespace() || matches!(c, ';' | '{' | '}');
        if ends && !word.is_empty() {
            // `${name}` is one word.
            if c == '{' && word.ends_with('$') {
                word.push(c);
                for c in signs.by_ref() {
                    word.push(c);
                    if c == '}' {
                        break;
                    }
                }
                continue;
            }
            if words.is_empty() {
                first = line;
            }
            words.push(std::mem::take(&mut word));
        }
        match c {
            '#' if word.is_empty() => {
                while signs.peek().is_some_and(|c| *c != '\n') {
                    signs.next();
                }
            }
            '"' | '\'' if word.is_empty() => {
                while let Some(next) = signs.next() {
                    if next == '\n' {
                        line += 1;
                    }
                    if next == '\\' {
                        word.extend(signs.next());
                    } else if next == c {
                        break;
                    } else {
                        word.push(next);
                    }
                }
                if word.is_empty() {
                    words.push(String::new());
                }
            }
            ';' | '{' => {
                if words.is_empty() {
                    continue;
                }
                let name = words.remove(0);
                let block = Block {
                    line: first,
                    words: std::mem::take(&mut words),
                    inside: Vec::new(),
                    name,
                };
                if c == '{' && block.name.ends_with("_by_lua_block") {
                    return Err("it holds Lua code, which I can't read".to_string());
                }
                if open.len() > 50 {
                    return Err("it has too many blocks inside each other".to_string());
                }
                open.push(block);
                if c == ';' {
                    close(&mut open)?;
                }
            }
            '}' => close(&mut open)?,
            _ if ends => {}
            _ => word.push(c),
        }
    }
    match open.pop() {
        Some(all) if open.is_empty() && words.is_empty() => Ok(all.inside),
        _ => Err("a } or ; is missing".to_string()),
    }
}

/// What a block gets from the blocks around it.
#[derive(Clone, Default)]
struct Around {
    /// `location /admin`, or the name of the server.
    what: String,
    /// Security headers that are set further out.
    headers: Vec<String>,
    /// Someone limited who may come in.
    limited: bool,
    /// `add_header_inherit merge` keeps the headers from outside.
    merges: bool,
}

const SECURITY_HEADERS: [&str; 5] = [
    "strict-transport-security",
    "content-security-policy",
    "x-frame-options",
    "x-content-type-options",
    "referrer-policy",
];

fn check_nginx(place: &str, blocks: &[Block], results: &mut Results) {
    walk(place, blocks, &Around::default(), results);
}

fn walk(place: &str, blocks: &[Block], outer: &Around, results: &mut Results) {
    let mut around = outer.clone();
    let words = |name: &'static str| blocks.iter().filter(move |b| b.name == name);
    let first = |block: &Block| block.words.first().map(|w| w.to_lowercase());
    for block in words("add_header_inherit") {
        around.merges = first(block).as_deref() == Some("merge");
    }
    around.limited |= ["deny", "auth_basic", "auth_request", "internal"]
        .iter()
        .any(|name| words(name).next().is_some());
    let own: Vec<String> = words("add_header").filter_map(first).collect();
    let here = |line: usize| {
        if around.what.is_empty() {
            format!("{place}: line {line}")
        } else {
            format!("{place}: {}", around.what)
        }
    };
    if let Some(line) = words("add_header").map(|b| b.line).next() {
        let lost: Vec<&str> = outer
            .headers
            .iter()
            .filter(|h| !own.contains(h))
            .map(String::as_str)
            .collect();
        if !lost.is_empty() && !around.merges {
            let saw = format!(
                "line {line}: add_header here switches off the ones from outside: {}",
                lost.join(", ")
            );
            results.problem(LOST, &here(line), &saw, Certainty::Proven);
        }
        if !around.merges {
            around.headers.clear();
        }
        let safe = own
            .into_iter()
            .filter(|h| SECURITY_HEADERS.contains(&h.as_str()));
        around.headers.extend(safe);
    }
    for block in blocks {
        let line = block.line;
        match block.name.as_str() {
            "autoindex" if first(block).as_deref() == Some("on") => {
                let saw = format!("line {line}: autoindex on shows all files to everyone");
                results.problem(LIST, &here(line), &saw, Certainty::Proven);
            }
            "ssl_protocols" => report_tls(&here(line), line, &block.words, results),
            "stub_status" if !around.limited => {
                let saw = format!("line {line}: everyone can open the status page");
                results.problem(STATUS, &here(line), &saw, Certainty::Proven);
            }
            "location" => {
                let (sign, path) = match &block.words[..] {
                    [path] => ("", path.as_str()),
                    [sign, path, ..] => (sign.as_str(), path.as_str()),
                    [] => ("", ""),
                };
                let alias = block.inside.iter().find(|b| b.name == "alias");
                if let Some(alias) = alias
                    && (sign.is_empty() || sign == "^~")
                    && !path.ends_with('/')
                    && alias.words.first().is_some_and(|a| a.ends_with('/'))
                {
                    let saw = format!(
                        "line {line}: {path} has no / at the end, but its alias has one. So \
                         {path}../ leads out of the folder"
                    );
                    let here = format!("{place}: location {path}");
                    results.problem(ESCAPE, &here, &saw, Certainty::Proven);
                }
                let inner = Around {
                    what: format!("location {}", block.words.join(" ")),
                    ..around.clone()
                };
                walk(place, &block.inside, &inner, results);
            }
            "server" if !block.inside.is_empty() => {
                let name = block.inside.iter().find(|b| b.name == "server_name");
                let name = name.and_then(|b| b.words.first());
                let inner = Around {
                    what: name.map_or(String::new(), |n| format!("server {n}")),
                    ..around.clone()
                };
                walk(place, &block.inside, &inner, results);
            }
            _ if !block.inside.is_empty() => walk(place, &block.inside, &around, results),
            _ => {}
        }
    }
}

fn report_tls(here: &str, line: usize, versions: &[String], results: &mut Results) {
    let old = |v: &&String| {
        matches!(
            v.to_lowercase().as_str(),
            "sslv2" | "sslv3" | "tlsv1" | "tlsv1.1"
        )
    };
    let old: Vec<&str> = versions.iter().filter(old).map(String::as_str).collect();
    if !old.is_empty() {
        let saw = format!("line {line}: it allows {}", old.join(", "));
        results.problem(OLD_TLS, here, &saw, Certainty::Proven);
    }
}

fn check_apache(place: &str, text: &str, results: &mut Results) {
    // The sections around a line, and if one of them limits who may come in.
    let mut open: Vec<(String, bool, Option<usize>)> = vec![(String::new(), false, None)];
    let report_status = |section: &(String, bool, Option<usize>), results: &mut Results| {
        if let (what, false, Some(line)) = section {
            let here = format!("{place}: {what}");
            let saw = format!("line {line}: everyone can open the status page");
            results.problem(STATUS, &here, &saw, Certainty::Proven);
        }
    };
    for (i, line) in text.lines().enumerate() {
        let number = i + 1;
        let line = line.trim();
        if line.starts_with("</") {
            if open.len() > 1
                && let Some(section) = open.pop()
            {
                report_status(&section, results);
            }
            continue;
        }
        if let Some(section) = line.strip_prefix('<') {
            let what = section.trim_end_matches('>').trim().to_string();
            let limited = open.last().is_some_and(|s| s.1);
            open.push((what, limited, None));
            continue;
        }
        let words: Vec<String> = line.split_whitespace().map(str::to_lowercase).collect();
        let Some((name, rest)) = words.split_first() else {
            continue;
        };
        let named = open.iter().rev().map(|s| &s.0);
        let what = named
            .into_iter()
            .find(|w| !w.is_empty() && !w.to_lowercase().starts_with("if"));
        let here = match what {
            Some(what) => format!("{place}: {what}"),
            None => format!("{place}: line {number}"),
        };
        let has = |word: &str| rest.iter().any(|w| w == word);
        match name.as_str() {
            "options" if has("indexes") || has("+indexes") || has("all") => {
                let saw = format!("line {number}: Indexes shows all files to everyone");
                results.problem(LIST, &here, &saw, Certainty::Proven);
            }
            "sslprotocol" => {
                let mut versions: Vec<String> = Vec::new();
                for word in rest {
                    let (sign, version) = match word.split_at_checked(1) {
                        Some((sign @ ("+" | "-"), version)) => (sign, version),
                        _ => ("", word.as_str()),
                    };
                    let named: Vec<String> = match version {
                        "all" => ["tlsv1", "tlsv1.1", "tlsv1.2", "tlsv1.3"]
                            .map(String::from)
                            .to_vec(),
                        one => vec![one.to_string()],
                    };
                    if sign == "-" {
                        versions.retain(|v| !named.contains(v));
                    } else {
                        versions.extend(named);
                    }
                }
                report_tls(&here, number, &versions, results);
            }
            "sethandler" if has("server-status") || has("server-info") => {
                if let Some(section) = open.last_mut() {
                    section.2 = Some(number);
                }
            }
            "require" if !has("granted") => {
                if let Some(section) = open.last_mut() {
                    section.1 = true;
                }
            }
            "deny" => {
                if let Some(section) = open.last_mut() {
                    section.1 = true;
                }
            }
            _ => {}
        }
    }
    for section in &open {
        report_status(section, results);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_help::problems;

    fn nginx(text: &str) -> Vec<String> {
        let blocks = parse(text).unwrap();
        problems(&IN_NGINX, |results| check_nginx("N", &blocks, results))
    }

    fn apache(text: &str) -> Vec<String> {
        problems(&IN_APACHE, |results| check_apache("A", text, results))
    }

    #[test]
    fn weak_nginx_settings() {
        let text = "http {\n  ssl_protocols TLSv1 TLSv1.2;\n  server {\n    server_name a.example;\n    add_header X-Frame-Options DENY;\n    location /img { alias /data/img/; }\n    location /files/ {\n      autoindex on;\n      add_header Cache-Control \"no-store; x\";\n    }\n    location = /status { stub_status; }\n  }\n}\n";
        assert_eq!(
            nginx(text),
            [
                "nginx-header-lost N: location /files/",
                "nginx-path-escape N: location /img",
                "server-folder-list N: location /files/",
                "server-old-tls N: line 2",
                "server-status-open N: location = /status",
            ]
        );
    }

    #[test]
    fn safe_nginx_settings() {
        let text = "# autoindex on;\nserver {\n  ssl_protocols TLSv1.2 TLSv1.3;\n  autoindex off;\n  add_header X-Frame-Options DENY;\n  location /img/ { alias /data/img/; }\n  location ~ ^/x(.*)$ { alias /data/; }\n  location /a { add_header X-Frame-Options DENY; add_header A b; }\n  location /b { add_header_inherit merge; add_header A ${b}c; }\n  location /s { stub_status; allow 127.0.0.1; deny all; }\n}\n";
        assert_eq!(nginx(text), Vec::<String>::new());
    }

    #[test]
    fn a_broken_file_is_not_fine() {
        for bad in [
            "server {",
            "}",
            "server { a } }",
            "a b",
            "content_by_lua_block { x }",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn apache_settings() {
        let weak = "SSLProtocol all -SSLv3\n<Directory /var/www>\n  Options Indexes FollowSymLinks\n  Require all granted\n</Directory>\n<Location /server-status>\n  SetHandler server-status\n</Location>\n";
        assert_eq!(
            apache(weak),
            [
                "server-folder-list A: Directory /var/www",
                "server-old-tls A: line 1",
                "server-status-open A: Location /server-status",
            ]
        );
        let safe = "SSLProtocol -all +TLSv1.2 +TLSv1.3\n<Directory /var/www>\n  Options -Indexes\n</Directory>\n<Location /server-status>\n  SetHandler server-status\n  Require local\n</Location>\n";
        assert_eq!(apache(safe), Vec::<String>::new());
    }
}
