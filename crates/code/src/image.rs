//! A Docker image on this computer: its packages, and secrets left inside.
//!
//! The image is saved to one temporary file and read from there. Nothing in it
//! is started, and no file from it is ever written to your disk.

use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::process::{Command, Stdio};

use ferrobreach_core::keys::{Key, fixed_keys};
use ferrobreach_core::results::{Certainty, Results};
use ferrobreach_core::scope::AllowedImage;
use serde_json::Value;

use crate::docker::is_password;
use crate::files::can_hold_text;
use crate::lists::Lists;
use crate::packages::{Package, World};
use crate::secrets::keys_in;
use crate::weak;

const SECRET: &str = "secret-in-image";
const ROOT: &str = "docker-root";
const CHECKS: [&str; 9] = [
    weak::ATTACKED,
    weak::HARMFUL,
    weak::SERIOUS,
    weak::WEAK,
    "image-package",
    "image-package-weak",
    "image-no-repair",
    SECRET,
    ROOT,
];

const MOST_IMAGE: u64 = 20 * 1024 * 1024 * 1024;
/// A small layer can unpack to an endless one.
const MOST_LAYER: u64 = 40 * 1024 * 1024 * 1024;
const MOST_FILES: usize = 2_000_000;
/// The package list of a Linux system can be some megabytes.
const MOST_LIST: u64 = 64 * 1024 * 1024;
const MOST_SMALL: u64 = 1024 * 1024;

/// Folders of the system and of packages. Their files come from others.
const NOT_YOURS: [&str; 15] = [
    "usr/share/",
    "usr/lib/",
    "usr/lib32/",
    "usr/lib64/",
    "usr/libexec/",
    "usr/include/",
    "usr/local/lib/",
    "usr/local/go/",
    "usr/local/include/",
    "usr/local/share/",
    "lib/",
    "proc/",
    "sys/",
    "var/lib/dpkg/",
    "var/cache/",
];

pub fn place_of(ticket: &AllowedImage) -> String {
    format!("image {}", ticket.name())
}

/// Gives back why the image was not read, if so.
pub fn check(
    ticket: &AllowedImage,
    lists: &mut Lists<'_>,
    results: &mut Results,
) -> Result<(), String> {
    if !results.wants(&CHECKS) {
        return Ok(());
    }
    let place = place_of(ticket);
    let content = match save(ticket.name()).and_then(Content::read) {
        Ok(content) => content,
        Err(why) => {
            for check in CHECKS {
                results.not_checked(check, &place, &why);
            }
            return Err(why);
        }
    };
    content.report(&place, lists, results);
    Ok(())
}

/// `docker save` works only with images that are already on this computer.
fn save(name: &str) -> Result<File, String> {
    let mut file = tempfile::tempfile().map_err(|e| e.to_string())?;
    let mut docker = Command::new("docker")
        .args(["image", "save", "--", name])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("docker does not start: {e}"))?;
    let Some(output) = docker.stdout.take() else {
        return Err("docker gives no answer".to_string());
    };
    let mut output = output.take(MOST_IMAGE);
    let size = std::io::copy(&mut output, &mut file).map_err(|e| e.to_string())?;
    drop(output);
    let end = docker.wait_with_output().map_err(|e| e.to_string())?;
    if size >= MOST_IMAGE {
        return Err("the image is too big".to_string());
    }
    if !end.status.success() {
        let why = String::from_utf8_lossy(&end.stderr);
        let why = why.lines().next().unwrap_or("no reason given");
        return Err(format!("docker can't save it: {why}"));
    }
    Ok(file)
}

/// What we keep of a file.
enum Kept {
    /// A list of the system, such as `var/lib/dpkg/status`.
    List(Vec<u8>),
    App(Vec<Package>),
}

#[derive(Default)]
struct Content {
    /// The files of all layers on top of each other, as the app sees them.
    kept: BTreeMap<String, (usize, Kept)>,
    /// The layer that wrote a file last.
    written: HashMap<String, usize>,
    keys: Vec<(usize, String, Key)>,
    config: Value,
    /// Layers that could not be read.
    unread: Vec<String>,
}

impl Content {
    fn read(mut file: File) -> Result<Content, String> {
        let text = |e: std::io::Error| format!("the image is broken: {e}");
        // Where every file of the saved image begins.
        let mut places: HashMap<String, (u64, u64)> = HashMap::new();
        file.rewind().map_err(text)?;
        let mut all = tar::Archive::new(&file);
        for entry in all.entries().map_err(text)? {
            let entry = entry.map_err(text)?;
            let name = entry.path().map_err(text)?.to_string_lossy().into_owned();
            places.insert(name, (entry.raw_file_position(), entry.size()));
        }
        let mut json = |name: &str| -> Result<Value, String> {
            let (start, size) = places.get(name).ok_or(format!("{name} is missing"))?;
            let mut bytes = Vec::new();
            file.seek(SeekFrom::Start(*start)).map_err(text)?;
            (&file)
                .take((*size).min(MOST_LIST))
                .read_to_end(&mut bytes)
                .map_err(text)?;
            serde_json::from_slice(&bytes).map_err(|e| format!("{name} is broken: {e}"))
        };
        let about = json("manifest.json")?;
        let config = json(about[0]["Config"].as_str().unwrap_or(""))?;
        let mut content = Content {
            config,
            ..Content::default()
        };
        let layers = about[0]["Layers"].as_array().cloned().unwrap_or_default();
        for (number, layer) in layers.iter().enumerate() {
            let name = layer.as_str().unwrap_or("");
            let Some((start, size)) = places.get(name) else {
                content
                    .unread
                    .push(format!("layer {} is missing", number + 1));
                continue;
            };
            file.seek(SeekFrom::Start(*start)).map_err(text)?;
            let mut first = [0; 4];
            let length = (&file).take(4).read(&mut first).map_err(text)?;
            file.seek(SeekFrom::Start(*start)).map_err(text)?;
            let raw = std::io::BufReader::new((&file).take(*size));
            let done = match first[..length] {
                [0x1f, 0x8b, ..] => content.layer(number, flate2::read::MultiGzDecoder::new(raw)),
                [0x28, 0xb5, 0x2f, 0xfd] => Err("it is packed with zstd".to_string()),
                _ => content.layer(number, raw),
            };
            if let Err(why) = done {
                content
                    .unread
                    .push(format!("layer {} was not read: {why}", number + 1));
            }
        }
        Ok(content)
    }

    fn layer(&mut self, number: usize, from: impl Read) -> Result<(), String> {
        let text = |e: std::io::Error| e.to_string();
        let mut all = tar::Archive::new(from.take(MOST_LAYER));
        for (count, entry) in all.entries().map_err(text)?.enumerate() {
            if count > MOST_FILES {
                return Err("it has too many files".to_string());
            }
            let mut entry = entry.map_err(text)?;
            let path = entry.path().map_err(text)?.to_string_lossy().into_owned();
            let path = path.trim_start_matches(['.', '/']).to_string();
            let (folder, name) = path.rsplit_once('/').unwrap_or(("", &path));
            // `.wh.name` means: this file of an earlier layer is deleted.
            if let Some(name) = name.strip_prefix(".wh.") {
                let gone = if name == ".wh..opq" {
                    folder.to_string()
                } else {
                    format!("{folder}/{name}")
                        .trim_start_matches('/')
                        .to_string()
                };
                let inside = format!("{gone}/");
                // An emptied folder can still get new files in the same layer.
                let stays = |path: &str| path != gone && !path.starts_with(&inside);
                self.kept
                    .retain(|path, (layer, _)| *layer == number || stays(path));
                self.written
                    .retain(|path, layer| *layer == number || stays(path));
                continue;
            }
            if !entry.header().entry_type().is_file() {
                continue;
            }
            let size = entry.size();
            let is_list = is_system_list(&path);
            if is_list || names_package(&path) {
                let most = if is_list { MOST_LIST } else { MOST_SMALL * 8 };
                let mut bytes = Vec::new();
                (&mut entry)
                    .take(most)
                    .read_to_end(&mut bytes)
                    .map_err(text)?;
                let kept = if is_list {
                    Kept::List(bytes)
                } else {
                    Kept::App(app_packages(&path, &bytes))
                };
                self.kept.insert(path, (number, kept));
            } else if size <= MOST_SMALL && may_be_yours(&path) {
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes).map_err(text)?;
                for key in keys_in(&path, &bytes) {
                    self.keys.push((number, path.clone(), key));
                }
                self.written.insert(path, number);
            }
        }
        Ok(())
    }

    fn report(&self, place: &str, lists: &mut Lists<'_>, results: &mut Results) {
        for why in &self.unread {
            for check in CHECKS {
                results.not_checked(check, place, why);
            }
        }
        self.report_secrets(place, results);

        let user = self.config["config"]["User"].as_str().unwrap_or("");
        if matches!(user.split(':').next(), Some("" | "root" | "0")) {
            let saw = "the image has no user of its own, so the app runs as root";
            results.problem(ROOT, place, saw, Certainty::Proven);
        } else {
            results.passed(ROOT, place);
        }

        let app: Vec<Package> = self
            .kept
            .values()
            .filter_map(|(_, k)| match k {
                Kept::App(packages) => Some(packages.clone()),
                Kept::List(_) => None,
            })
            .flatten()
            .collect();
        match self.system_packages() {
            Ok(packages) => weak::judge_system(place, &packages, lists, results),
            Err(why) => {
                for check in ["image-package", "image-package-weak", "image-no-repair"] {
                    results.not_checked(check, place, &why);
                }
            }
        }
        weak::judge(place, &app, lists, results);
    }

    fn list(&self, path: &str) -> Option<String> {
        match self.kept.get(path) {
            Some((_, Kept::List(bytes))) => Some(String::from_utf8_lossy(bytes).into_owned()),
            _ => None,
        }
    }

    fn system_packages(&self) -> Result<Vec<Package>, String> {
        let about = self
            .list("usr/lib/os-release")
            .or(self.list("etc/os-release"))
            .unwrap_or_default();
        let world = weak::system_world(&about)?;
        let mut all = Vec::new();
        for (path, (_, kept)) in &self.kept {
            let Kept::List(bytes) = kept else { continue };
            let text = String::from_utf8_lossy(bytes);
            if path.starts_with("var/lib/dpkg/") {
                all.extend(dpkg(&text, &world));
            } else if path.ends_with("apk/db/installed") {
                all.extend(apk(&text, &world));
            }
        }
        all.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
        all.dedup();
        if all.is_empty() {
            return Err("I found no list of its system packages".to_string());
        }
        Ok(all)
    }

    fn report_secrets(&self, place: &str, results: &mut Results) {
        let mut shown: Vec<&str> = Vec::new();
        for (layer, path, key) in &self.keys {
            if shown.contains(&key.value.as_str()) {
                continue;
            }
            shown.push(&key.value);
            let saw = if self.written.get(path) == Some(layer) {
                format!("line {}: {}", key.line, key.in_words())
            } else {
                format!(
                    "{} was deleted or replaced later, but it is still inside layer {} of the image",
                    key.in_words(),
                    layer + 1
                )
            };
            let here = format!("{place}: /{path}: {}", key.what);
            results.problem(SECRET, &here, &saw, key.certainty);
        }
        let words = |list: &Value| -> Vec<String> {
            let texts = list.as_array().into_iter().flatten();
            texts
                .filter_map(|v| v.as_str().or(v["created_by"].as_str()))
                .map(|t| t.to_string())
                .collect()
        };
        for setting in words(&self.config["config"]["Env"]) {
            if let Some((name, value)) = setting.split_once('=')
                && (is_password(name, value) || !fixed_keys(value).is_empty())
            {
                let saw = format!("the setting {name} has a fixed value inside the image");
                let here = format!("{place}: {name}");
                results.problem(SECRET, &here, &saw, Certainty::Proven);
            }
        }
        for step in words(&self.config["history"]) {
            // `RUN |1 TOKEN=abc /bin/sh -c ...`: the values of ARG.
            let given = step.split_once('|').map_or("", |(_, rest)| rest);
            let given = given.split(" /bin/").next().unwrap_or("");
            for (name, value) in given.split_whitespace().filter_map(|w| w.split_once('=')) {
                if is_password(name, value) {
                    let saw = format!("the history of the image shows the value of {name}");
                    let here = format!("{place}: {name}");
                    results.problem(SECRET, &here, &saw, Certainty::Proven);
                }
            }
            for key in fixed_keys(&step).iter().filter(|k| !k.only_header) {
                let saw = format!("the history of the image shows {}", key.in_words());
                let here = format!("{place}: history: {}", key.what);
                results.problem(SECRET, &here, &saw, key.certainty);
            }
        }
        results.passed_if_quiet(SECRET, place);
    }
}

fn is_system_list(path: &str) -> bool {
    matches!(
        path,
        "etc/os-release"
            | "usr/lib/os-release"
            | "var/lib/dpkg/status"
            | "lib/apk/db/installed"
            | "usr/lib/apk/db/installed"
    ) || path.starts_with("var/lib/dpkg/status.d/") && !path.ends_with(".md5sums")
}

fn may_be_yours(path: &str) -> bool {
    !NOT_YOURS.iter().any(|folder| path.starts_with(folder))
        && ![
            "node_modules/",
            "site-packages/",
            "dist-packages/",
            "/gems/",
        ]
        .iter()
        .any(|word| path.contains(word))
        && can_hold_text(path)
}

/// Files that say which package is installed here.
fn names_package(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    match parts[..] {
        [.., "node_modules", name, "package.json"] => !name.starts_with('@'),
        [.., "node_modules", scope, _, "package.json"] => scope.starts_with('@'),
        [.., folder, "METADATA"] => folder.ends_with(".dist-info"),
        [.., folder, "PKG-INFO"] => folder.ends_with(".egg-info"),
        [.., "specifications", file] | [.., "specifications", "default", file] => {
            file.ends_with(".gemspec")
        }
        [.., "vendor", "composer", "installed.json"] => true,
        _ => false,
    }
}

fn app_packages(path: &str, bytes: &[u8]) -> Vec<Package> {
    let one = |world: World, name: &str, version: &str| Package {
        name: world.tidy(name),
        world,
        version: version.trim().to_string(),
        dev: false,
    };
    let file = path.rsplit('/').next().unwrap_or(path);
    let json = || serde_json::from_slice::<Value>(bytes).unwrap_or_default();
    match file {
        "package.json" => {
            let about = json();
            let (name, version) = (about["name"].as_str(), about["version"].as_str());
            let both = name.zip(version);
            both.map(|(n, v)| one(World::Npm, n, v))
                .into_iter()
                .collect()
        }
        "METADATA" | "PKG-INFO" => {
            let text = String::from_utf8_lossy(bytes);
            let word = |name: &str| text.lines().find_map(|l| l.strip_prefix(name));
            let both = word("Name: ").zip(word("Version: "));
            both.map(|(n, v)| one(World::PyPI, n.trim(), v))
                .into_iter()
                .collect()
        }
        "installed.json" => {
            let about = json();
            let list = about["packages"].as_array().cloned().unwrap_or_default();
            list.iter()
                .filter_map(|p| p["name"].as_str().zip(p["version"].as_str()))
                .map(|(n, v)| one(World::Packagist, n, v.trim_start_matches(['v', 'V'])))
                .collect()
        }
        // `nokogiri-1.16.0-x86_64-linux.gemspec`
        gem => {
            let gem = gem.trim_end_matches(".gemspec");
            let digit = |i: &usize| gem[i + 1..].starts_with(|c: char| c.is_ascii_digit());
            let dash = gem.match_indices('-').map(|(i, _)| i).find(digit);
            let both = dash.map(|i| (&gem[..i], &gem[i + 1..]));
            both.map(|(n, v)| one(World::RubyGems, n, v.split('-').next().unwrap_or(v)))
                .into_iter()
                .collect()
        }
    }
}

fn dpkg(text: &str, world: &World) -> Vec<Package> {
    let mut all = Vec::new();
    for block in text.split("\n\n") {
        let word = |name: &str| {
            let line = block.lines().find_map(|l| l.strip_prefix(name));
            line.map(|l| l.trim().to_string())
        };
        let installed = word("Status:").is_none_or(|s| s.ends_with(" installed"));
        let (Some(name), Some(version), true) = (word("Package:"), word("Version:"), installed)
        else {
            continue;
        };
        // The lists name the source package: `Source: glibc (2.36-9)`.
        let source = word("Source:").unwrap_or(name);
        let (name, version) = match source.split_once(" (") {
            Some((name, own)) => (name.to_string(), own.trim_end_matches(')').to_string()),
            None => (source, version),
        };
        all.push(Package {
            world: world.clone(),
            name,
            version,
            dev: false,
        });
    }
    all
}

fn apk(text: &str, world: &World) -> Vec<Package> {
    let mut all = Vec::new();
    for block in text.split("\n\n") {
        let word = |name: &str| block.lines().find_map(|l| l.strip_prefix(name));
        if let (Some(name), Some(version)) = (word("o:").or(word("P:")), word("V:")) {
            all.push(Package {
                world: world.clone(),
                name: name.to_string(),
                version: version.to_string(),
                dev: false,
            });
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(tar: &mut tar::Builder<Vec<u8>>, path: &str, bytes: &[u8]) {
        let mut head = tar::Header::new_gnu();
        head.set_size(bytes.len() as u64);
        head.set_mode(0o644);
        head.set_cksum();
        tar.append_data(&mut head, path, bytes).unwrap();
    }

    fn pack(files: &[(&str, &str)]) -> Vec<u8> {
        let mut tar = tar::Builder::new(Vec::new());
        for (path, text) in files {
            add(&mut tar, path, text.as_bytes());
        }
        tar.into_inner().unwrap()
    }

    fn image(layers: &[Vec<u8>], config: &str) -> Content {
        let mut tar = tar::Builder::new(Vec::new());
        let names: Vec<String> = (0..layers.len()).map(|i| format!("l{i}")).collect();
        for (name, layer) in names.iter().zip(layers) {
            add(&mut tar, name, layer);
        }
        add(&mut tar, "c", config.as_bytes());
        let about = serde_json::json!([{ "Config": "c", "Layers": names }]).to_string();
        add(&mut tar, "manifest.json", about.as_bytes());
        let mut file = tempfile::tempfile().unwrap();
        std::io::Write::write_all(&mut file, &tar.into_inner().unwrap()).unwrap();
        Content::read(file).unwrap()
    }

    #[test]
    fn packages_come_from_all_layers_on_top_of_each_other() {
        let first = pack(&[
            ("etc/os-release", "ID=debian\nVERSION_ID=\"12\"\n"),
            (
                "var/lib/dpkg/status",
                "Package: libc6\nStatus: install ok installed\nSource: glibc (2.36-9)\nVersion: 2.36-9+b1\n\nPackage: old\nStatus: deinstall ok config-files\nVersion: 1\n",
            ),
            (
                "app/node_modules/a/package.json",
                r#"{"name":"a","version":"1.0.0"}"#,
            ),
            (
                "app/node_modules/b/package.json",
                r#"{"name":"b","version":"1.0.0"}"#,
            ),
            ("usr/lib/ruby/specifications/net-http-1.2-java.gemspec", ""),
        ]);
        let second = pack(&[("app/node_modules/.wh.b", "")]);
        let image = image(&[first, second], "{}");
        let system = image.system_packages().unwrap();
        assert_eq!(
            (system[0].name.as_str(), system[0].version.as_str()),
            ("glibc", "2.36-9")
        );
        assert_eq!(system.len(), 1);
        let app: Vec<String> = image
            .kept
            .values()
            .filter_map(|(_, k)| match k {
                Kept::App(all) => all.first().map(|p| format!("{} {}", p.name, p.version)),
                Kept::List(_) => None,
            })
            .collect();
        assert_eq!(app, ["a 1.0.0", "net-http 1.2"]);
    }

    #[test]
    fn a_deleted_secret_is_still_inside() {
        let key = format!("KEY=\"{}{}\"", "AKIA", "ABCDEFGHIJKLMNOP");
        let first = pack(&[
            ("app/.env", &key),
            ("app/now", &format!("{key}1").replace("MNOP\"1", "MNOQ\"")),
        ]);
        let second = pack(&[("app/.wh..env", "")]);
        let config = r#"{"config": {"Env": ["PATH=/bin", "DB_PASSWORD=hunter2"]},
            "history": [{"created_by": "RUN |1 API_TOKEN=abc /bin/sh -c x"}]}"#;
        let image = image(&[first, second], config);
        let mut results = Results::of_files(&[SECRET]);
        image.report_secrets("I", &mut results);
        let list = results.finish(std::iter::empty(), "");
        let all: Vec<String> = list
            .iter()
            .map(|r| format!("{} {:?}", r.place, r.outcome))
            .collect();
        assert_eq!(all.len(), 4, "{all:?}");
        assert!(all[0].starts_with("I: /app/.env: AWS key") && all[0].contains("still inside"));
        assert!(all[1].starts_with("I: /app/now") && !all[1].contains("still inside"));
        assert!(all[2].starts_with("I: DB_PASSWORD"));
        assert!(all[3].starts_with("I: API_TOKEN"));
        assert!(
            !all.iter()
                .any(|t| t.contains("hunter2") || t.contains("ABCDEF"))
        );
    }

    #[test]
    fn a_broken_layer_is_trouble() {
        let image = image(&[vec![0x28, 0xb5, 0x2f, 0xfd, 1, 2]], "{}");
        assert!(image.unread[0].contains("zstd"));
        assert!(image.system_packages().is_err());
    }
}
