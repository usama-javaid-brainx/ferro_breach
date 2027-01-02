//! Colours for the terminal. They disappear by themselves when the output goes
//! to a file, and they never carry a meaning that is not also written as a word.

use anstyle::{AnsiColor, Style};
use ferrobreach_core::checklist::Severity;

pub const BOLD: Style = Style::new().bold();
pub const QUIET: Style = Style::new().dimmed();
pub const GOOD: Style = AnsiColor::Green.on_default().bold();

pub const WORST_FIRST: [Severity; 4] = [
    Severity::Critical,
    Severity::High,
    Severity::Medium,
    Severity::Low,
];

pub fn of(severity: Severity) -> Style {
    match severity {
        Severity::Critical => AnsiColor::Magenta.on_default().bold(),
        Severity::High => AnsiColor::Red.on_default().bold(),
        Severity::Medium => AnsiColor::Yellow.on_default().bold(),
        Severity::Low => AnsiColor::Blue.on_default().bold(),
    }
}

/// A bar of at most `width` blocks. One problem is always visible.
pub fn bar(count: usize, most: usize, width: usize) -> String {
    let blocks = (count * width).div_ceil(most.max(1)).min(width);
    "█".repeat(blocks)
}

/// Break a text into lines between words, with spaces in front.
pub fn wrap(text: &str, indent: usize) -> String {
    const WIDTH: usize = 78;
    let start = " ".repeat(indent);
    let mut lines = vec![start.clone()];
    for word in text.split_whitespace() {
        let line = lines.last().map_or(0, |l| l.chars().count());
        if line > indent && line + 1 + word.chars().count() > WIDTH {
            lines.push(start.clone());
        }
        if let Some(line) = lines.last_mut() {
            if line.len() > indent {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_shows_even_one_problem_among_many() {
        assert_eq!(bar(0, 9, 20), "");
        assert_eq!(bar(1, 900, 20), "█");
        assert_eq!(bar(9, 9, 20).chars().count(), 20);
        assert_eq!(bar(0, 0, 20), "");
    }

    #[test]
    fn long_texts_break_between_words() {
        let text = wrap(&"word ".repeat(40), 4);
        assert!(text.lines().all(|l| l.starts_with("    word")));
        assert!(text.lines().all(|l| l.chars().count() <= 78));
    }
}
