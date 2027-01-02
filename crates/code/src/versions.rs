//! Which of two versions is newer? Every package world has its own rules:
//! `1.0-rc1` is older than `1.0` for Composer, and `1.0~rc1` for Debian.

use std::cmp::Ordering;

/// The rules for writing versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rules {
    /// npm, Go and Rust.
    Semver,
    /// The same, but big and small letters are equal.
    Nuget,
    Gem,
    Composer,
    Python,
    Maven,
    Debian,
    Alpine,
}

pub fn compare(rules: Rules, a: &str, b: &str) -> Ordering {
    match rules {
        Rules::Semver => semver(a, b),
        Rules::Nuget => semver(&a.to_lowercase(), &b.to_lowercase()),
        Rules::Gem => gem(a, b),
        Rules::Composer => composer(a, b),
        Rules::Python => python(a, b),
        Rules::Maven => maven(a, b),
        Rules::Debian => debian(a, b),
        Rules::Alpine => alpine(a, b),
    }
}

/// Numbers can be longer than any number type, so compare them as text.
fn number(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.trim_start_matches('0'), b.trim_start_matches('0'));
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// The run at the start where `fits` is true, and the rest.
fn cut(text: &str, fits: impl Fn(char) -> bool) -> (&str, &str) {
    let end = text.find(|c| !fits(c)).unwrap_or(text.len());
    text.split_at(end)
}

/// `1a22` becomes `1`, `a`, `22`.
fn runs(text: &str) -> Vec<&str> {
    let mut rest = text;
    let mut all = Vec::new();
    while let Some(first) = rest.chars().next() {
        let digit = first.is_ascii_digit();
        let (run, next) = cut(rest, |c| c.is_ascii_digit() == digit);
        all.push(run);
        rest = next;
    }
    all
}

fn semver(a: &str, b: &str) -> Ordering {
    // Numbers, then what comes after the first `-`. Everything after `+` is ignored.
    fn parts(text: &str) -> (Vec<&str>, Option<&str>) {
        let text = text.trim().trim_start_matches(['v', 'V', '=']);
        let text = text.split('+').next().unwrap_or(text);
        let (numbers, early) = match text.split_once('-') {
            Some((numbers, early)) => (numbers, Some(early)),
            None => (text, None),
        };
        (numbers.split('.').collect(), early)
    }
    let ((a, early_a), (b, early_b)) = (parts(a), parts(b));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (
            a.get(i).copied().unwrap_or("0"),
            b.get(i).copied().unwrap_or("0"),
        );
        let order = part(x, y);
        if order.is_ne() {
            return order;
        }
    }
    return match (early_a, early_b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let (mut a, mut b) = (a.split('.'), b.split('.'));
            loop {
                match (a.next(), b.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(x), Some(y)) => {
                        let order = part(x, y);
                        if order.is_ne() {
                            return order;
                        }
                    }
                }
            }
        }
    };

    fn part(x: &str, y: &str) -> Ordering {
        match (is_number(x), is_number(y)) {
            (true, true) => number(x, y),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => x.cmp(y),
        }
    }
}

fn gem(a: &str, b: &str) -> Ordering {
    /// Zeros at the end, and before the first letter, say nothing.
    fn parts(text: &str) -> Vec<String> {
        let text = text.trim().replace('-', ".pre.");
        let all: Vec<String> = text
            .split('.')
            .flat_map(runs)
            .map(|r| r.to_string())
            .collect();
        let letter = all.iter().position(|p| !is_number(p)).unwrap_or(all.len());
        let (numbers, rest) = all.split_at(letter);
        [numbers, rest]
            .iter()
            .flat_map(|half| {
                let zero = |p: &String| is_number(p) && p.trim_matches('0').is_empty();
                let end = half.iter().rposition(|p| !zero(p)).map_or(0, |i| i + 1);
                half[..end].to_vec()
            })
            .collect()
    }
    let (a, b) = (parts(a), parts(b));
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).map_or("0", String::as_str);
        let y = b.get(i).map_or("0", String::as_str);
        let order = match (is_number(x), is_number(y)) {
            (true, true) => number(x, y),
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => x.cmp(y),
        };
        if order.is_ne() {
            return order;
        }
    }
    Ordering::Equal
}

/// The same order as `version_compare` of PHP, which Composer uses.
fn composer(a: &str, b: &str) -> Ordering {
    fn parts(text: &str) -> Vec<String> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        text.split(['-', '_', '+', '.'])
            .flat_map(|p| if p.is_empty() { vec![""] } else { runs(p) })
            .map(|p| p.to_string())
            .collect()
    }
    fn weight(word: &str) -> usize {
        if word.starts_with("RC") {
            return 3;
        }
        let order = ["dev", "a", "b", "rc", "#", "p"];
        order.iter().position(|o| word.starts_with(o)).unwrap_or(0)
    }
    let (a, b) = (parts(a), parts(b));
    for i in 0..a.len().max(b.len()) {
        // `#` stands for a number, or for the end of the version.
        let (x, y) = (
            a.get(i).map_or("#", String::as_str),
            b.get(i).map_or("#", String::as_str),
        );
        let order = match (is_number(x), is_number(y)) {
            (true, true) => number(x, y),
            (true, false) if i >= b.len() => Ordering::Greater,
            (false, true) if i >= a.len() => Ordering::Less,
            (true, false) => weight("#").cmp(&weight(y)),
            (false, true) => weight(x).cmp(&weight("#")),
            (false, false) => weight(x).cmp(&weight(y)),
        };
        if order.is_ne() {
            return order;
        }
    }
    Ordering::Equal
}

/// The rules of PEP 440.
fn python(a: &str, b: &str) -> Ordering {
    struct Parts {
        epoch: String,
        numbers: Vec<String>,
        /// dev only, a, b, rc, or finished.
        stage: u8,
        stage_number: String,
        post: Option<String>,
        /// A dev version is older than the same one without it.
        dev: Option<String>,
        local: Vec<String>,
    }
    fn read(text: &str) -> Option<Parts> {
        let text = text.trim().to_lowercase();
        let text = text.strip_prefix('v').unwrap_or(&text);
        let (text, local) = text.split_once('+').unwrap_or((text, ""));
        let (epoch, text) = text.split_once('!').unwrap_or(("0", text));
        let (numbers, mut rest) = cut(text, |c| c.is_ascii_digit() || c == '.');
        let mut numbers: Vec<String> = numbers
            .split('.')
            .filter(|n| !n.is_empty())
            .map(|n| n.to_string())
            .collect();
        if numbers.is_empty() || !is_number(epoch) {
            return None;
        }
        while numbers.len() > 1
            && numbers
                .last()
                .is_some_and(|n| n.trim_matches('0').is_empty())
        {
            numbers.pop();
        }
        let (mut stage, mut stage_number, mut post, mut dev) = (4, "0".to_string(), None, None);
        while !rest.is_empty() {
            let dash = rest.starts_with('-');
            rest = rest.trim_start_matches(['.', '-', '_']);
            let (word, next) = cut(rest, |c| c.is_ascii_alphabetic());
            let next_number = next.trim_start_matches(['.', '-', '_']);
            let (digits, after) = cut(next_number, |c| c.is_ascii_digit());
            // `1.0a.dev1`: the number after the dot belongs to the next word.
            let (digits, after) = if digits.is_empty() {
                ("0", next)
            } else {
                (digits, after)
            };
            match word {
                "a" | "alpha" => (stage, stage_number) = (1, digits.to_string()),
                "b" | "beta" => (stage, stage_number) = (2, digits.to_string()),
                "c" | "rc" | "pre" | "preview" => (stage, stage_number) = (3, digits.to_string()),
                "post" | "rev" | "r" => post = Some(digits.to_string()),
                "" if dash && is_number(digits) && next != after => post = Some(digits.to_string()),
                "dev" => dev = Some(digits.to_string()),
                _ => return None,
            }
            rest = after;
        }
        if dev.is_some() && stage == 4 && post.is_none() {
            stage = 0;
        }
        Some(Parts {
            epoch: epoch.to_string(),
            numbers,
            stage,
            stage_number,
            post,
            dev,
            local: local
                .split(['.', '-', '_'])
                .filter(|p| !p.is_empty())
                .map(|p| p.to_string())
                .collect(),
        })
    }
    fn maybe(a: &Option<String>, b: &Option<String>, missing: Ordering) -> Ordering {
        match (a, b) {
            (Some(a), Some(b)) => number(a, b),
            (None, None) => Ordering::Equal,
            (None, Some(_)) => missing,
            (Some(_), None) => missing.reverse(),
        }
    }
    let (x, y) = match (read(a), read(b)) {
        (Some(x), Some(y)) => (x, y),
        // Very old versions follow no rule. They are older than all others.
        (None, None) => return a.cmp(b),
        (None, Some(_)) => return Ordering::Less,
        (Some(_), None) => return Ordering::Greater,
    };
    let mut order = number(&x.epoch, &y.epoch);
    for i in 0..x.numbers.len().max(y.numbers.len()) {
        let part = |p: &Parts| p.numbers.get(i).cloned().unwrap_or_default();
        order = order.then_with(|| number(&part(&x), &part(&y)));
    }
    order
        .then(x.stage.cmp(&y.stage))
        .then_with(|| number(&x.stage_number, &y.stage_number))
        .then_with(|| maybe(&x.post, &y.post, Ordering::Less))
        .then_with(|| maybe(&x.dev, &y.dev, Ordering::Greater))
        .then_with(|| {
            for i in 0..x.local.len().max(y.local.len()) {
                let order = match (x.local.get(i), y.local.get(i)) {
                    (None, _) => Ordering::Less,
                    (_, None) => Ordering::Greater,
                    (Some(a), Some(b)) => match (is_number(a), is_number(b)) {
                        (true, true) => number(a, b),
                        (true, false) => Ordering::Greater,
                        (false, true) => Ordering::Less,
                        (false, false) => a.cmp(b),
                    },
                };
                if order.is_ne() {
                    return order;
                }
            }
            Ordering::Equal
        })
}

/// See <https://maven.apache.org/pom.html#version-order-specification>.
fn maven(a: &str, b: &str) -> Ordering {
    #[derive(PartialEq, Clone)]
    struct Token {
        dash: bool,
        value: String,
        missing: bool,
    }
    fn read(text: &str) -> Vec<Token> {
        let text = text.to_lowercase();
        let mut tokens: Vec<Token> = Vec::new();
        let mut dash = false;
        for piece in text.split_inclusive(['.', '-']) {
            let word = piece.trim_end_matches(['.', '-']);
            let words = if word.is_empty() {
                vec![""]
            } else {
                runs(word)
            };
            for (i, run) in words.iter().enumerate() {
                let last = i + 1 == words.len();
                let value = match *run {
                    "" => "0",
                    "cr" => "rc",
                    "ga" | "final" | "release" => "",
                    "a" if !last => "alpha",
                    "b" if !last => "beta",
                    "m" if !last => "milestone",
                    other => other,
                };
                let short = value.trim_start_matches('0');
                tokens.push(Token {
                    dash: dash || i > 0,
                    value: match (is_number(value), short.is_empty()) {
                        (true, true) => "0".to_string(),
                        (true, false) => short.to_string(),
                        _ => value.to_string(),
                    },
                    missing: false,
                });
            }
            dash = piece.ends_with('-');
        }
        if text.ends_with(['.', '-']) {
            tokens.push(Token {
                dash,
                value: "0".to_string(),
                missing: false,
            });
        }
        // Cut the zeros at the end, and before every dash.
        let mut i = tokens.len().saturating_sub(1);
        while i > 0 {
            if matches!(tokens[i].value.as_str(), "0" | "") {
                tokens.remove(i);
                i -= 1;
                continue;
            }
            while i > 0 && !tokens[i].dash {
                i -= 1;
            }
            i = i.saturating_sub(1);
        }
        tokens
    }
    /// What the shorter version has at this place.
    fn filler(other: &Token) -> Token {
        let value = if other.dash || other.value == "sp" {
            ""
        } else {
            "0"
        };
        Token {
            dash: other.dash,
            value: value.to_string(),
            missing: true,
        }
    }
    fn known(word: &str) -> usize {
        let order = ["alpha", "beta", "milestone", "rc", "snapshot", "", "sp"];
        order.iter().position(|o| *o == word).unwrap_or(order.len())
    }
    let (a, b) = (read(a), read(b));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = match (a.get(i), b.get(i)) {
            (Some(x), Some(y)) => (x.clone(), y.clone()),
            (Some(x), None) => (x.clone(), filler(x)),
            (None, Some(y)) => (filler(y), y.clone()),
            (None, None) => break,
        };
        if x.dash == y.dash && x.value == y.value {
            continue;
        }
        if x.dash != y.dash && i > 0 {
            // ".word" < "-word" < "-number" < ".number"
            let rank = |t: &Token| match (is_number(&t.value), t.dash) {
                (false, false) => 0,
                (false, true) => 1,
                (true, true) => 2,
                (true, false) => 3,
            };
            return rank(&x).cmp(&rank(&y));
        }
        let (nx, ny) = (is_number(&x.value), is_number(&y.value));
        return match (nx, ny) {
            (true, true) => number(&x.value, &y.value),
            (true, false) if !x.missing => Ordering::Greater,
            (false, true) if !y.missing => Ordering::Less,
            _ => known(&x.value).cmp(&known(&y.value)).then_with(|| {
                if known(&x.value) == known("unknown") {
                    x.value.cmp(&y.value)
                } else {
                    Ordering::Equal
                }
            }),
        };
    }
    Ordering::Equal
}

/// The rules of `dpkg`, also for Ubuntu.
fn debian(a: &str, b: &str) -> Ordering {
    fn parts(text: &str) -> (&str, &str, &str) {
        let text = text.trim();
        let (epoch, rest) = text.split_once(':').unwrap_or(("0", text));
        let (version, revision) = rest.rsplit_once('-').unwrap_or((rest, "0"));
        (epoch, version, revision)
    }
    /// `~` comes before the end of the text, and letters before other signs.
    fn weight(c: Option<char>) -> i64 {
        match c {
            Some('~') => -1,
            None => 0,
            Some(c) if c.is_ascii_digit() => 0,
            Some(c) if c.is_ascii_alphabetic() => i64::from(u32::from(c)),
            Some(c) => i64::from(u32::from(c)) + 256,
        }
    }
    fn piece(mut a: &str, mut b: &str) -> Ordering {
        while !a.is_empty() || !b.is_empty() {
            let (word_a, rest_a) = cut(a, |c| !c.is_ascii_digit());
            let (word_b, rest_b) = cut(b, |c| !c.is_ascii_digit());
            let (mut x, mut y) = (word_a.chars(), word_b.chars());
            loop {
                let (x, y) = (x.next(), y.next());
                if x.is_none() && y.is_none() {
                    break;
                }
                let order = weight(x).cmp(&weight(y));
                if order.is_ne() {
                    return order;
                }
            }
            let (digits_a, next_a) = cut(rest_a, |c| c.is_ascii_digit());
            let (digits_b, next_b) = cut(rest_b, |c| c.is_ascii_digit());
            let order = number(digits_a, digits_b);
            if order.is_ne() {
                return order;
            }
            (a, b) = (next_a, next_b);
        }
        Ordering::Equal
    }
    let (a, b) = (parts(a), parts(b));
    number(a.0, b.0)
        .then_with(|| piece(a.1, b.1))
        .then_with(|| piece(a.2, b.2))
}

/// The rules of `apk`.
fn alpine(a: &str, b: &str) -> Ordering {
    struct Parts<'a> {
        numbers: Vec<&'a str>,
        letter: &'a str,
        words: Vec<(usize, &'a str)>,
        build: &'a str,
        rest: &'a str,
    }
    const WORDS: [&str; 10] = [
        "alpha", "beta", "pre", "rc", "", "cvs", "svn", "git", "hg", "p",
    ];
    fn read(text: &str) -> Parts<'_> {
        let (numbers, mut rest) = cut(text, |c| c.is_ascii_digit() || c == '.');
        let letters = usize::from(rest.starts_with(|c: char| c.is_ascii_lowercase()));
        let (letter, next) = rest.split_at(letters);
        rest = next;
        let mut words = Vec::new();
        while let Some(next) = rest.strip_prefix('_') {
            let (word, after) = cut(next, |c| c.is_ascii_lowercase());
            let Some(weight) = WORDS.iter().position(|w| *w == word && !w.is_empty()) else {
                break;
            };
            let (digits, after) = cut(after, |c| c.is_ascii_digit());
            words.push((weight, digits));
            rest = after;
        }
        if let Some(hash) = rest.strip_prefix('~') {
            rest = cut(hash, |c| c.is_ascii_hexdigit()).1;
        }
        let mut build = "";
        if let Some(next) = rest.strip_prefix("-r") {
            (build, rest) = cut(next, |c| c.is_ascii_digit());
        }
        Parts {
            numbers: numbers.split('.').filter(|n| !n.is_empty()).collect(),
            letter,
            words,
            build,
            rest,
        }
    }
    let (x, y) = (read(a), read(b));
    if !x.rest.is_empty() && !y.rest.is_empty() {
        // Neither follows the rules.
        return a.cmp(b);
    }
    for i in 0..x.numbers.len().max(y.numbers.len()) {
        let (n, m) = (x.numbers.get(i), y.numbers.get(i));
        let order = match (n, m) {
            // `1.01` is older than `1.1`.
            (Some(n), Some(m)) if i > 0 && (n.starts_with('0') || m.starts_with('0')) => n.cmp(m),
            _ => number(n.unwrap_or(&"0"), m.unwrap_or(&"0")),
        };
        if order.is_ne() {
            return order;
        }
    }
    let mut order = x.letter.cmp(y.letter);
    for i in 0..x.words.len().max(y.words.len()) {
        let word = |p: &Parts<'_>| p.words.get(i).map_or(4, |w| w.0);
        let digits = |p: &Parts<'_>| p.words.get(i).map_or(String::new(), |w| w.1.to_string());
        order = order
            .then_with(|| word(&x).cmp(&word(&y)))
            .then_with(|| number(&digits(&x), &digits(&y)));
    }
    order
        .then_with(|| number(x.build, y.build))
        .then_with(|| y.rest.is_empty().cmp(&x.rest.is_empty()).reverse())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_package_world_has_its_own_order() {
        for (rules, older, newer) in [
            (Rules::Semver, "1.9.0", "1.10.0"),
            (Rules::Semver, "1.0.0-rc.2", "1.0.0-rc.10"),
            (Rules::Semver, "1.0.0-rc.1", "1.0.0"),
            (Rules::Semver, "v0.9", "1.0.0"),
            (Rules::Gem, "1.2.4.beta", "1.2.4"),
            (Rules::Gem, "3.2", "3.10"),
            (Rules::Composer, "1.0-RC1", "1.0"),
            (Rules::Composer, "v9.1", "9.1.1"),
            (Rules::Python, "1.0.dev1", "1.0a1"),
            (Rules::Python, "1.0rc1", "1.0"),
            (Rules::Python, "1.0", "1.0.post1"),
            (Rules::Python, "9.0", "1!1.0"),
            (Rules::Maven, "1.0-alpha-1", "1.0-SNAPSHOT"),
            (Rules::Maven, "1.0-rc1", "1.0"),
            (Rules::Maven, "1.0", "1.0-sp"),
            (Rules::Debian, "1.0~rc1-1", "1.0-1"),
            (Rules::Debian, "2.36-9+deb12u2", "2.36-9+deb12u10"),
            (Rules::Debian, "9.0-1", "1:1.0-1"),
            (Rules::Alpine, "3.1.4_rc1-r0", "3.1.4-r0"),
            (Rules::Alpine, "3.1.4-r5", "3.1.4-r10"),
            (Rules::Alpine, "1.2", "1.2a"),
        ] {
            assert_eq!(compare(rules, older, newer), Ordering::Less, "{older}");
            assert_eq!(compare(rules, newer, older), Ordering::Greater, "{newer}");
        }
        for (rules, a, b) in [
            (Rules::Semver, "v1.0.0+build", "1.0"),
            (Rules::Gem, "1.0", "1"),
            (Rules::Python, "1.0", "1.0.0"),
            (Rules::Maven, "1.0.ga", "1"),
            (Rules::Debian, "0:1.0", "1.0-0"),
        ] {
            assert_eq!(compare(rules, a, b), Ordering::Equal, "{a}");
        }
    }

    #[test]
    fn strange_versions_never_stop_the_tool() {
        let all = [Rules::Semver, Rules::Gem, Rules::Composer, Rules::Python];
        let more = [Rules::Maven, Rules::Debian, Rules::Alpine];
        let strange = ["", "-", "...", "é1ü", "_", "1_", "-r", "~", "1!", "+", ":"];
        for rules in all.into_iter().chain(more) {
            for a in strange {
                for b in strange {
                    compare(rules, a, b);
                }
            }
        }
    }
}
