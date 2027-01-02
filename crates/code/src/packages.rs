//! Which packages does a project use? The lock files know it exactly.

use serde_json::Value;

use crate::files::file_name;
use crate::versions::Rules;

/// Where packages come from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum World {
    Npm,
    RubyGems,
    Packagist,
    PyPI,
    Maven,
    NuGet,
    Go,
    Crates,
    /// With its version, such as `12`.
    Debian(String),
    /// Such as `24.04:LTS`.
    Ubuntu(String),
    /// Such as `v3.22`.
    Alpine(String),
}

impl World {
    /// The name in the OSV list.
    pub fn name(&self) -> String {
        match self {
            World::Npm => "npm".into(),
            World::RubyGems => "RubyGems".into(),
            World::Packagist => "Packagist".into(),
            World::PyPI => "PyPI".into(),
            World::Maven => "Maven".into(),
            World::NuGet => "NuGet".into(),
            World::Go => "Go".into(),
            World::Crates => "crates.io".into(),
            World::Debian(version) => format!("Debian:{version}"),
            World::Ubuntu(version) => format!("Ubuntu:{version}"),
            World::Alpine(version) => format!("Alpine:{version}"),
        }
    }

    /// The list to download. One list holds all versions of a Linux system. The
    /// lists for a single version still exist, but nobody has updated them since
    /// October 2024.
    pub fn list(&self) -> String {
        match self {
            World::Debian(_) => "Debian".into(),
            World::Ubuntu(_) => "Ubuntu".into(),
            World::Alpine(_) => "Alpine".into(),
            other => other.name(),
        }
    }

    pub fn is_system(&self) -> bool {
        matches!(self, World::Debian(_) | World::Ubuntu(_) | World::Alpine(_))
    }

    pub fn rules(&self) -> Rules {
        match self {
            World::Npm | World::Go | World::Crates => Rules::Semver,
            World::NuGet => Rules::Nuget,
            World::RubyGems => Rules::Gem,
            World::Packagist => Rules::Composer,
            World::PyPI => Rules::Python,
            World::Maven => Rules::Maven,
            World::Debian(_) | World::Ubuntu(_) => Rules::Debian,
            World::Alpine(_) => Rules::Alpine,
        }
    }

    /// `My.Package` and `my-package` are the same for Python.
    pub fn tidy(&self, name: &str) -> String {
        tidy(&self.name(), name)
    }
}

/// One way to write a package name, for the same list.
pub fn tidy(list: &str, name: &str) -> String {
    match list {
        "PyPI" => {
            let parts: Vec<&str> = name
                .split(['-', '_', '.'])
                .filter(|p| !p.is_empty())
                .collect();
            parts.join("-").to_lowercase()
        }
        "NuGet" | "Packagist" => name.to_lowercase(),
        _ => name.to_string(),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Package {
    pub world: World,
    pub name: String,
    pub version: String,
    /// Only used while developing, and not in the finished app.
    pub dev: bool,
}

/// The packages of one lock file.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    pub packages: Vec<Package>,
    /// What this file does not say.
    pub unclear: Option<String>,
}

type Read = fn(&str) -> Result<Found, String>;

/// How to read this file, if it is a lock file.
pub fn reader(path: &str) -> Option<Read> {
    let name = file_name(path);
    Some(match name.as_str() {
        "package-lock.json" | "npm-shrinkwrap.json" => npm,
        "yarn.lock" => yarn,
        "pnpm-lock.yaml" => pnpm,
        "bun.lock" => bun,
        "gemfile.lock" | "gems.locked" => gemfile,
        "composer.lock" => composer,
        "poetry.lock" | "uv.lock" | "pdm.lock" => python_lock,
        "pipfile.lock" => pipfile,
        "go.mod" => go_mod,
        "cargo.lock" => cargo,
        "packages.lock.json" => nuget,
        "gradle.lockfile" | "buildscript-gradle.lockfile" => gradle,
        "pom.xml" => pom,
        _ if name.starts_with("requirements") && name.ends_with(".txt") => requirements,
        _ => return None,
    })
}

/// Files that name packages without exact versions, and the lock files that
/// must lie next to them or in a folder above.
pub fn locks_for(path: &str) -> Option<&'static [&'static str]> {
    let name = file_name(path);
    Some(match name.as_str() {
        "package.json" => &[
            "package-lock.json",
            "npm-shrinkwrap.json",
            "yarn.lock",
            "pnpm-lock.yaml",
            "bun.lock",
        ],
        "gemfile" => &["gemfile.lock"],
        "composer.json" => &["composer.lock"],
        "pipfile" => &["pipfile.lock"],
        "pyproject.toml" => &["poetry.lock", "uv.lock", "pdm.lock", "requirements.txt"],
        "build.gradle" | "build.gradle.kts" => &["gradle.lockfile"],
        "cargo.toml" => &["cargo.lock"],
        _ if name.ends_with(".csproj") => &["packages.lock.json"],
        _ => return None,
    })
}

/// Does this file name any package at all?
pub fn names_packages(path: &str, text: &str) -> bool {
    match file_name(path).as_str() {
        "package.json" => text.contains("ependencies\""),
        "composer.json" => text.contains("\"require"),
        "pyproject.toml" => text.contains("dependencies"),
        "build.gradle" | "build.gradle.kts" => text.contains("dependencies"),
        "cargo.toml" => text.contains("dependencies"),
        "gemfile" => text.contains("gem "),
        "pipfile" => text.contains("packages]"),
        _ => text.contains("<PackageReference"),
    }
}

fn found(packages: Vec<Package>) -> Result<Found, String> {
    Ok(Found {
        packages,
        unclear: None,
    })
}

fn package(world: World, name: &str, version: &str, dev: bool) -> Package {
    Package {
        name: world.tidy(name),
        world,
        version: version.trim().to_string(),
        dev,
    }
}

fn json(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("it has a mistake: {e}"))
}

fn npm(text: &str) -> Result<Found, String> {
    let lock = json(text)?;
    let mut all = Vec::new();
    if let Some(packages) = lock["packages"].as_object() {
        for (path, about) in packages {
            // Parts of the project itself have no node_modules in their path.
            let Some((_, name)) = path.rsplit_once("node_modules/") else {
                continue;
            };
            let name = about["name"].as_str().unwrap_or(name);
            if let Some(version) = about["version"].as_str() {
                let dev = about["dev"] == true || about["devOptional"] == true;
                all.push(package(World::Npm, name, version, dev));
            }
        }
    } else {
        npm_old(&lock["dependencies"], &mut all, 0);
    }
    found(all)
}

fn npm_old(dependencies: &Value, all: &mut Vec<Package>, depth: usize) {
    let Some(list) = dependencies.as_object().filter(|_| depth < 100) else {
        return;
    };
    for (name, about) in list {
        if let Some(version) = about["version"].as_str() {
            // "npm:real-name@1.2.3" is another package under this name.
            let (name, version) = match version.strip_prefix("npm:") {
                Some(other) => other.rsplit_once('@').unwrap_or((name, other)),
                None => (name.as_str(), version),
            };
            all.push(package(World::Npm, name, version, about["dev"] == true));
        }
        npm_old(&about["dependencies"], all, depth + 1);
    }
}

/// `@a/b@^1.0` becomes `@a/b` and `^1.0`.
fn split_at_version(text: &str) -> Option<(&str, &str)> {
    let at = text.get(1..)?.find('@')? + 1;
    Some((&text[..at], &text[at + 1..]))
}

fn yarn(text: &str) -> Result<Found, String> {
    let mut all = Vec::new();
    let mut name = None;
    let bare = |text: &str| text.trim().trim_matches('"').to_string();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        if !line.starts_with(' ') {
            // `"@a/b@^1.0", "@a/b@^1.1":`
            let first = line.split(',').next().unwrap_or(line);
            let first = first.trim().trim_end_matches(':').trim_matches('"');
            name = split_at_version(first).and_then(|(name, wanted)| {
                match wanted.split_once(':') {
                    Some(("npm", other)) => {
                        Some(split_at_version(other).map_or(name, |(real, _)| real))
                    }
                    // A folder of the project itself, or a changed copy.
                    Some(("workspace" | "link" | "portal" | "file" | "patch", _)) => None,
                    _ => Some(name),
                }
                .map(|n| n.to_string())
            });
            continue;
        }
        let line = line.strip_prefix("  ").unwrap_or(line);
        if let Some(version) = line.strip_prefix("version")
            && version.starts_with([' ', ':'])
            && let Some(name) = name.take()
        {
            let version = bare(version.trim_start_matches(':'));
            all.push(package(World::Npm, &name, &version, false));
        }
    }
    if all.is_empty() && text.contains("version") {
        return Err("I don't understand this file".into());
    }
    found(all)
}

pub fn yaml(text: &str) -> Result<Value, String> {
    serde_saphyr::from_str(text).map_err(|e| {
        let why = e.to_string();
        format!("it has a mistake: {}", why.lines().next().unwrap_or(""))
    })
}

fn pnpm(text: &str) -> Result<Found, String> {
    let lock = yaml(text)?;
    let mut all = Vec::new();
    for (key, about) in lock["packages"].as_object().into_iter().flatten() {
        let key = key.trim_start_matches('/');
        let key = key.split('(').next().unwrap_or(key);
        // `@a/b@1.0.0`, and in older files `@a/b/1.0.0_x`.
        let parts = split_at_version(key).or_else(|| {
            let (name, version) = key.rsplit_once('/')?;
            Some((name, version.split('_').next().unwrap_or(version)))
        });
        let Some((name, version)) = parts else {
            continue;
        };
        if version.starts_with(|c: char| c.is_ascii_digit()) {
            all.push(package(World::Npm, name, version, about["dev"] == true));
        }
    }
    found(all)
}

fn bun(text: &str) -> Result<Found, String> {
    let lock = json(&without_extra_commas(text))?;
    let mut all = Vec::new();
    for about in lock["packages"].as_object().into_iter().flatten() {
        let Some((name, version)) = about.1[0].as_str().and_then(split_at_version) else {
            continue;
        };
        if version.starts_with(|c: char| c.is_ascii_digit()) {
            all.push(package(World::Npm, name, version, false));
        }
    }
    found(all)
}

/// Bun writes JSON with a comma after the last entry.
fn without_extra_commas(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let (mut in_text, mut escaped) = (false, false);
    for (i, c) in text.char_indices() {
        if in_text {
            in_text = escaped || c != '"';
            escaped = c == '\\' && !escaped;
        } else if c == '"' {
            in_text = true;
        } else if c == ',' && text[i + 1..].trim_start().starts_with(['}', ']']) {
            continue;
        }
        clean.push(c);
    }
    clean
}

fn gemfile(text: &str) -> Result<Found, String> {
    let mut all = Vec::new();
    let mut from_git = 0;
    let mut section = "";
    for line in text.lines() {
        if !line.starts_with(' ') {
            section = line.trim();
        }
        let Some(gem) = line.strip_prefix("    ").filter(|g| !g.starts_with(' ')) else {
            continue;
        };
        if section == "GIT" {
            from_git += 1;
        }
        if section != "GEM" {
            continue;
        }
        if let Some((name, version)) = gem.split_once(" (") {
            // `1.16.0-x86_64-linux`: after the dash comes the kind of computer.
            let version = version.trim_end_matches(')');
            let version = version.split('-').next().unwrap_or(version);
            all.push(package(World::RubyGems, name, version, false));
        }
    }
    Ok(Found {
        packages: all,
        unclear: (from_git > 0).then(|| {
            format!("{from_git} of its packages come straight from a Git project, without a version that the lists know")
        }),
    })
}

fn composer(text: &str) -> Result<Found, String> {
    let lock = json(text)?;
    let mut all = Vec::new();
    for (list, dev) in [("packages", false), ("packages-dev", true)] {
        for about in lock[list].as_array().into_iter().flatten() {
            if let (Some(name), Some(version)) = (about["name"].as_str(), about["version"].as_str())
            {
                let version = version.trim_start_matches(['v', 'V']);
                all.push(package(World::Packagist, name, version, dev));
            }
        }
    }
    found(all)
}

fn read_toml(text: &str) -> Result<toml::Table, String> {
    text.parse::<toml::Table>()
        .map_err(|e| format!("it has a mistake: {}", e.message()))
}

/// `[[package]]` blocks with a name and a version.
fn toml_packages(text: &str, world: &World) -> Result<Found, String> {
    let lock = read_toml(text)?;
    let mut all = Vec::new();
    let packages = lock.get("package").and_then(|p| p.as_array());
    for about in packages.into_iter().flatten() {
        let word = |name: &str| about.get(name).and_then(|v| v.as_str());
        let source = about.get("source");
        let own = match source {
            // The project itself, in a Cargo.lock.
            None => *world == World::Crates,
            Some(toml::Value::Table(t)) => ["virtual", "editable", "directory", "path"]
                .iter()
                .any(|k| t.contains_key(*k)),
            Some(_) => false,
        };
        if let (Some(name), Some(version), false) = (word("name"), word("version"), own) {
            let dev = word("category") == Some("dev");
            all.push(package(world.clone(), name, version, dev));
        }
    }
    found(all)
}

fn python_lock(text: &str) -> Result<Found, String> {
    toml_packages(text, &World::PyPI)
}

fn cargo(text: &str) -> Result<Found, String> {
    toml_packages(text, &World::Crates)
}

fn pipfile(text: &str) -> Result<Found, String> {
    let lock = json(text)?;
    let mut all = Vec::new();
    for (list, dev) in [("default", false), ("develop", true)] {
        for (name, about) in lock[list].as_object().into_iter().flatten() {
            if let Some(version) = about["version"].as_str() {
                let version = version.trim_start_matches('=');
                all.push(package(World::PyPI, name, version, dev));
            }
        }
    }
    found(all)
}

fn requirements(text: &str) -> Result<Found, String> {
    let mut all = Vec::new();
    let mut open = 0;
    for line in text.replace("\\\n", " ").lines() {
        let line = line.split(" #").next().unwrap_or(line).trim();
        if line.is_empty() || line.starts_with(['#', '-']) {
            continue;
        }
        let line = line.split([';']).next().unwrap_or(line);
        let line = line.split(" --").next().unwrap_or(line);
        let exact = line
            .split_once("==")
            .filter(|(_, v)| !v.contains(['*', ',']));
        match exact {
            Some((name, version)) => {
                let name = name.split('[').next().unwrap_or(name).trim();
                let version = version.trim_start_matches('=');
                all.push(package(World::PyPI, name, version, false));
            }
            None => open += 1,
        }
    }
    Ok(Found {
        packages: all,
        unclear: (open > 0)
            .then(|| format!("{open} packages have no exact version, so I can't compare them")),
    })
}

fn go_mod(text: &str) -> Result<Found, String> {
    let mut all = Vec::new();
    // `replace a => b v1.2.3`: the app uses b in the place of a.
    let mut replaced: Vec<(String, String, Option<Package>)> = Vec::new();
    let mut block = "";
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or(line).trim();
        let words: Vec<&str> = line.split_whitespace().collect();
        let (kind, words) = match words[..] {
            [start, "("] => {
                block = start;
                continue;
            }
            [")"] => {
                block = "";
                continue;
            }
            [kind @ ("require" | "replace"), ref rest @ ..] => (kind, rest.to_vec()),
            _ => (block, words),
        };
        let go = |name: &str, version: &str| {
            package(World::Go, name, version.trim_start_matches('v'), false)
        };
        match (kind, &words[..]) {
            ("require", [name, version]) => all.push(go(name, version)),
            ("replace", [old, rest @ ..]) => {
                let Some(arrow) = rest.iter().position(|w| *w == "=>") else {
                    continue;
                };
                let version = if arrow == 0 { "" } else { rest[0] };
                let version = version.trim_start_matches('v');
                let new = match &rest[arrow + 1..] {
                    [name, version] => Some(go(name, version)),
                    // A folder next to this one.
                    _ => None,
                };
                replaced.push((old.to_string(), version.to_string(), new));
            }
            _ => {}
        }
    }
    let all = all.into_iter().filter_map(|one| {
        let fits = |(old, version, _): &&(String, String, Option<Package>)| {
            *old == one.name && (version.is_empty() || *version == one.version)
        };
        match replaced.iter().find(fits) {
            Some((_, _, new)) => new.clone(),
            None => Some(one),
        }
    });
    found(all.collect())
}

fn nuget(text: &str) -> Result<Found, String> {
    let lock = json(text)?;
    let mut all = Vec::new();
    for (_, list) in lock["dependencies"].as_object().into_iter().flatten() {
        for (name, about) in list.as_object().into_iter().flatten() {
            if let Some(version) = about["resolved"].as_str() {
                all.push(package(World::NuGet, name, version, false));
            }
        }
    }
    found(all)
}

fn gradle(text: &str) -> Result<Found, String> {
    let mut all = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let (package_name, uses) = line.split_once('=').unwrap_or((line, ""));
        if let Some((name, version)) = package_name.rsplit_once(':')
            && name.contains(':')
        {
            let dev = !uses.is_empty() && uses.split(',').all(|u| u.starts_with("test"));
            all.push(package(World::Maven, name, version, dev));
        }
    }
    found(all)
}

fn pom(text: &str) -> Result<Found, String> {
    let file = roxmltree::Document::parse(text).map_err(|e| format!("it has a mistake: {e}"))?;
    let word = |node: roxmltree::Node<'_, '_>, name: &str| {
        let child = node.children().find(|c| c.tag_name().name() == name)?;
        Some(child.text()?.trim().to_string())
    };
    let property = |name: &str| {
        let all = file
            .descendants()
            .find(|n| n.tag_name().name() == "properties")?;
        word(all, name)
    };
    let mut all = Vec::new();
    let mut open = 0;
    for node in file.descendants() {
        if node.tag_name().name() != "dependency" {
            continue;
        }
        let (Some(group), Some(artifact)) = (word(node, "groupId"), word(node, "artifactId"))
        else {
            continue;
        };
        let version = word(node, "version").and_then(|version| {
            match version.strip_prefix("${").and_then(|v| v.strip_suffix('}')) {
                Some(name) => property(name),
                None => Some(version),
            }
        });
        match version.filter(|v| !v.contains(['$', '[', '('])) {
            Some(version) => {
                let dev = word(node, "scope").as_deref() == Some("test");
                let name = format!("{group}:{artifact}");
                all.push(package(World::Maven, &name, &version, dev));
            }
            None => open += 1,
        }
    }
    let mut unclear =
        "it names only the packages you chose yourself, not the ones that they bring along"
            .to_string();
    if open > 0 {
        unclear.push_str(&format!(". {open} of them have no exact version here"));
    }
    Ok(Found {
        packages: all,
        unclear: Some(unclear),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(name: &str, text: &str) -> Vec<String> {
        let found = reader(name).unwrap()(text).unwrap();
        found
            .packages
            .iter()
            .map(|p| {
                let dev = if p.dev { " dev" } else { "" };
                format!("{} {}{dev}", p.name, p.version)
            })
            .collect()
    }

    #[test]
    fn npm_lock_files() {
        let new = r#"{"packages": {"": {"version": "1.0.0"}, "node_modules/a": {"version": "1.2.3"},
            "node_modules/a/node_modules/@b/c": {"version": "2.0.0", "dev": true},
            "node_modules/other": {"name": "real", "version": "3.0.0"}, "apps/web": {"version": "9"},
            "node_modules/web": {"link": true}}}"#;
        assert_eq!(
            read("package-lock.json", new),
            ["a 1.2.3", "@b/c 2.0.0 dev", "real 3.0.0"]
        );
        let old = r#"{"dependencies": {"a": {"version": "1.0.0", "dependencies":
            {"b": {"version": "npm:@x/y@2.0.0"}}}}}"#;
        assert_eq!(read("package-lock.json", old), ["a 1.0.0", "@x/y 2.0.0"]);
    }

    #[test]
    fn other_javascript_lock_files() {
        let old = "# yarn lockfile v1\n\n\"@a/b@^1.0\", \"@a/b@^1.1\":\n  version \"1.1.0\"\n  dependencies:\n    version \"^9\"\n\nc@1:\n  version \"1.0.0\"\n";
        assert_eq!(read("yarn.lock", old), ["@a/b 1.1.0", "c 1.0.0"]);
        let new = "__metadata:\n  version: 8\n\n\"c@npm:^1.0\":\n  version: 1.0.5\n  resolution: \"c@npm:1.0.5\"\n\n\"app@workspace:.\":\n  version: 0.0.0-use.local\n";
        assert_eq!(read("yarn.lock", new), ["c 1.0.5"]);
        let pnpm = "packages:\n  '@a/b@1.0.0(c@2.0.0)':\n    resolution: {integrity: x}\n  /d@3.0.0:\n    dev: true\n  /@e/f/4.0.0_x:\n    dev: false\n";
        assert_eq!(
            read("pnpm-lock.yaml", pnpm),
            ["@e/f 4.0.0", "d 3.0.0 dev", "@a/b 1.0.0"]
        );
        let bun = r#"{"packages": {"a": ["a@1.0.0", "", {}, "sha,]"], "w": ["w@workspace:x"],},}"#;
        assert_eq!(read("bun.lock", bun), ["a 1.0.0"]);
    }

    #[test]
    fn ruby_php_and_python_lock_files() {
        let gems = "GIT\n  specs:\n    mine (1.0)\n\nGEM\n  remote: https://rubygems.org/\n  specs:\n    nokogiri (1.16.0-x86_64-linux)\n      racc (~> 1.4)\n    rails (7.1.0)\n\nDEPENDENCIES\n  rails\n";
        assert_eq!(
            read("Gemfile.lock", gems),
            ["nokogiri 1.16.0", "rails 7.1.0"]
        );
        let gems = reader("Gemfile.lock").unwrap()(gems).unwrap();
        assert!(gems.unclear.unwrap().starts_with("1 of"));
        let php = r#"{"packages": [{"name": "Laravel/framework", "version": "v11.0.0"}],
            "packages-dev": [{"name": "a/b", "version": "1.0"}]}"#;
        assert_eq!(
            read("composer.lock", php),
            ["laravel/framework 11.0.0", "a/b 1.0 dev"]
        );
        let uv = "[[package]]\nname = \"My_App\"\nversion = \"0\"\nsource = { virtual = \".\" }\n[[package]]\nname = \"Zope.Interface\"\nversion = \"5.0\"\nsource = { registry = \"x\" }\n";
        assert_eq!(read("uv.lock", uv), ["zope-interface 5.0"]);
        let pip = reader("requirements-dev.txt").unwrap()(
            "# x\nDjango[argon2]==4.2.1 ; python_version > '3' # y\n-r other.txt\nflask>=2\nrequests==2.0 \\\n  --hash=sha256:x\n",
        )
        .unwrap();
        assert_eq!(pip.packages.len(), 2);
        assert_eq!(pip.packages[0].version, "4.2.1");
        assert_eq!(pip.packages[1].version, "2.0");
        assert!(pip.unclear.unwrap().starts_with("1 package"));
        let pipfile =
            r#"{"default": {"a": {"version": "==1.0"}}, "develop": {"b": {"version": "==2.0"}}}"#;
        assert_eq!(read("Pipfile.lock", pipfile), ["a 1.0", "b 2.0 dev"]);
    }

    #[test]
    fn java_dotnet_go_and_rust_lock_files() {
        let go = "module x\ngo 1.22\nrequire a.example/b v1.0.0\nrequire (\n\tc.example/d v2.0.0 // indirect\n)\nexclude (\n\te.example/f v3.0.0\n)\n";
        assert_eq!(
            read("go.mod", go),
            ["a.example/b 1.0.0", "c.example/d 2.0.0"]
        );
        let go = "require a.example/b v1.0.0\nrequire (\n c.example/d v2.0.0\n e.example/f v1.0.0\n)\nreplace a.example/b => x.example/b v1.5.0\nreplace (\n c.example/d v9.0.0 => ../own\n e.example/f v1.0.0 => ./f\n)\n";
        assert_eq!(
            read("go.mod", go),
            ["x.example/b 1.5.0", "c.example/d 2.0.0"]
        );
        let rust = "[[package]]\nname = \"mine\"\nversion = \"0.1.0\"\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\nsource = \"registry+x\"\n";
        assert_eq!(read("Cargo.lock", rust), ["a 1.0.0"]);
        let net = r#"{"dependencies": {"net8.0": {"Newtonsoft.Json": {"resolved": "12.0.1"}, "mine": {"type": "Project"}}}}"#;
        assert_eq!(read("packages.lock.json", net), ["newtonsoft.json 12.0.1"]);
        let gradle = "# x\na.b:c:1.0=compileClasspath,testRuntime\nd:e:2.0=testRuntime\nempty=x\n";
        assert_eq!(
            read("gradle.lockfile", gradle),
            ["a.b:c 1.0", "d:e 2.0 dev"]
        );
        let java = "<project xmlns='http://maven.apache.org/POM/4.0.0'><properties><v>2.0</v></properties><dependencies><dependency><groupId>a</groupId><artifactId>b</artifactId><version>${v}</version></dependency><dependency><groupId>c</groupId><artifactId>d</artifactId></dependency></dependencies></project>";
        let java = reader("pom.xml").unwrap()(java).unwrap();
        assert_eq!(java.packages[0].name, "a:b");
        assert_eq!(java.packages[0].version, "2.0");
        assert!(java.unclear.unwrap().contains("1 of them"));
    }

    #[test]
    fn a_broken_file_is_an_error_and_never_empty() {
        for name in [
            "package-lock.json",
            "composer.lock",
            "poetry.lock",
            "pom.xml",
        ] {
            assert!(reader(name).unwrap()("{ broken").is_err(), "{name}");
        }
    }
}
