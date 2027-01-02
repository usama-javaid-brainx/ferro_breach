//! `ferrobreach view`: the results as a screen in the terminal.

use std::error::Error;
use std::io::IsTerminal;
use std::path::Path;

use anstream::println;
use ferrobreach_core::checklist::Severity;
use ferrobreach_core::store::Status;
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};

use crate::clean;
use crate::overview::{Overview, Problem, in_words, sure};
use crate::paint::{self, WORST_FIRST};
use crate::scan::show_bars;

pub fn run(data: &Path, target: Option<&str>) -> Result<(), Box<dyn Error>> {
    let all = Overview::load(data, target)?;
    if !std::io::stdout().is_terminal() || !std::io::stdin().is_terminal() {
        // A file or a build server can't show a screen, so print a list.
        show_bars(&all);
        for Problem { finding, card } in &all.open {
            println!(
                "{}  {:<9} {}  {}",
                finding.name(),
                card.severity.word(),
                card.title,
                clean(&finding.place)
            );
        }
        return Ok(());
    }
    let mut screen = Screen::new(all);
    // ratatui gives the terminal back in order, also when something breaks.
    let done = ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            terminal.draw(|frame| screen.draw(frame))?;
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
                && screen.press(key)
            {
                return Ok(());
            }
        }
    });
    Ok(done?)
}

struct Screen {
    all: Overview,
    chosen: ListState,
    /// Show only this severity.
    severity: Option<Severity>,
    /// Show the repaired problems instead of the open ones.
    repaired: bool,
    search: String,
    typing: bool,
    /// The whole fix card is open, scrolled down by this many lines.
    card: Option<u16>,
}

impl Screen {
    fn new(all: Overview) -> Screen {
        Screen {
            all,
            chosen: ListState::default().with_selected(Some(0)),
            severity: None,
            repaired: false,
            search: String::new(),
            typing: false,
            card: None,
        }
    }

    fn shown(&self) -> Vec<&Problem> {
        let list = if self.repaired {
            &self.all.closed
        } else {
            &self.all.open
        };
        let word = self.search.to_lowercase();
        list.iter()
            .filter(|p| self.severity.is_none_or(|s| p.card.severity == s))
            .filter(|p| {
                let text = format!("{} {} {}", p.finding.name(), p.card.title, p.finding.place);
                text.to_lowercase().contains(&word)
            })
            .collect()
    }

    fn current(&self) -> Option<&Problem> {
        self.shown().get(self.chosen.selected()?).copied()
    }

    /// Gives back true when the person wants to leave.
    fn press(&mut self, key: KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return key.code == KeyCode::Char('c');
        }
        if self.typing {
            match key.code {
                KeyCode::Char(letter) => self.search.push(letter),
                KeyCode::Backspace => {
                    self.search.pop();
                }
                KeyCode::Esc => {
                    self.search.clear();
                    self.typing = false;
                }
                KeyCode::Enter => self.typing = false,
                _ => {}
            }
            self.chosen.select(Some(0));
            return false;
        }
        if let Some(line) = self.card {
            match key.code {
                KeyCode::Esc | KeyCode::Enter | KeyCode::Left => self.card = None,
                KeyCode::Down | KeyCode::Char('j') => self.card = Some(line.saturating_add(1)),
                KeyCode::Up | KeyCode::Char('k') => self.card = Some(line.saturating_sub(1)),
                KeyCode::PageDown | KeyCode::Char(' ') => {
                    self.card = Some(line.saturating_add(10));
                }
                KeyCode::PageUp => self.card = Some(line.saturating_sub(10)),
                KeyCode::Char('q') => return true,
                _ => {}
            }
            return false;
        }
        match key.code {
            KeyCode::Char('q') => return true,
            KeyCode::Down | KeyCode::Char('j') => self.chosen.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.chosen.select_previous(),
            KeyCode::Enter if self.current().is_some() => self.card = Some(0),
            KeyCode::Char('/') => self.typing = true,
            KeyCode::Char('r') => {
                self.repaired = !self.repaired;
                self.chosen.select(Some(0));
            }
            KeyCode::Char('f') => {
                self.severity = match self.severity {
                    None => Some(Severity::Critical),
                    Some(Severity::Critical) => Some(Severity::High),
                    Some(Severity::High) => Some(Severity::Medium),
                    Some(Severity::Medium) => Some(Severity::Low),
                    Some(Severity::Low) => None,
                };
                self.chosen.select(Some(0));
            }
            KeyCode::Esc => {
                self.search.clear();
                self.severity = None;
                self.chosen.select(Some(0));
            }
            _ => {}
        }
        false
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [top, middle, bottom] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(5),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let count = format!("{} open problems", self.all.open.len());
        let title = Line::from(vec![
            " Ferrobreach ".bold().reversed(),
            format!("  {}   ", clean(&self.all.target)).bold(),
            format!("scan of {}   ", in_words(&self.all.scan.time)).into(),
            count.bold(),
        ]);
        frame.render_widget(title, top);

        if let Some(line) = self.card {
            // Stop at the end of the card, and not somewhere below it.
            let end = self.draw_card(frame, middle, line);
            self.card = Some(line.min(end));
            let keys = " Up/Down: scroll   Enter: back to the list   q: quit";
            frame.render_widget(keys.dim(), bottom);
            return;
        }
        let [bars, list, short] = Layout::vertical([
            Constraint::Length(6),
            Constraint::Min(3),
            Constraint::Length(9),
        ])
        .areas(middle);
        self.draw_bars(frame, bars);
        self.draw_list(frame, list);
        self.draw_short(frame, short);
        let keys = if self.typing {
            " Type to search   Enter: done   Esc: clear"
        } else {
            " Up/Down: choose   Enter: full fix   f: severity   /: search   r: repaired   q: quit"
        };
        frame.render_widget(keys.dim(), bottom);
    }

    fn draw_bars(&self, frame: &mut Frame, area: Rect) {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)])
                .areas(area);
        let most = WORST_FIRST.map(|s| self.all.count(s)).into_iter().max();
        let width = usize::from(left.width.saturating_sub(20));
        let bars: Vec<Line> = WORST_FIRST
            .into_iter()
            .map(|severity| {
                let count = self.all.count(severity);
                Line::from(vec![
                    format!(" {:<9}{count:>3}  ", severity.word()).into(),
                    Span::styled(
                        paint::bar(count, most.unwrap_or(0), width),
                        colour(severity),
                    ),
                ])
            })
            .collect();
        let frame_line = Block::new().borders(Borders::TOP).title(" How bad ");
        frame.render_widget(Paragraph::new(bars).block(frame_line), left);

        let severity = self.severity.map_or("all", Severity::word);
        let list = if self.repaired { "repaired" } else { "open" };
        let cursor = if self.typing { "_" } else { "" };
        let filters = vec![
            Line::from(format!(" List      {list}")),
            Line::from(format!(" Severity  {severity}")),
            Line::from(format!(" Search    {}{cursor}", self.search)),
        ];
        let frame_line = Block::new().borders(Borders::TOP).title(" Filter ");
        frame.render_widget(Paragraph::new(filters).block(frame_line), right);
    }

    fn draw_list(&mut self, frame: &mut Frame, area: Rect) {
        let rows: Vec<ListItem> = self
            .shown()
            .iter()
            .map(|p| {
                ListItem::new(Line::from(vec![
                    format!("{}  ", p.finding.name()).into(),
                    Span::styled(
                        format!("{:<9} ", p.card.severity.word()),
                        colour(p.card.severity),
                    ),
                    format!("{}  ", p.card.title).into(),
                    clean(&p.finding.place).dim(),
                ]))
            })
            .collect();
        let title = if self.repaired {
            " Repaired "
        } else {
            " Problems "
        };
        let frame_line = Block::new().borders(Borders::TOP).title(title);
        if rows.is_empty() {
            let text = if self.severity.is_some() || !self.search.is_empty() {
                " Nothing fits this filter. Press Esc to clear it."
            } else {
                " Nothing here."
            };
            frame.render_widget(Paragraph::new(text).block(frame_line), area);
            return;
        }
        let list = List::new(rows)
            .block(frame_line)
            .highlight_symbol(" > ")
            .highlight_style(Modifier::BOLD | Modifier::REVERSED);
        frame.render_stateful_widget(list, area, &mut self.chosen);
    }

    /// The chosen problem in a few lines.
    fn draw_short(&self, frame: &mut Frame, area: Rect) {
        let frame_line = Block::new().borders(Borders::TOP).title(" In short ");
        let lines = match self.current() {
            None => Vec::new(),
            Some(p) => vec![
                named(
                    "Saw",
                    &format!("{} ({})", clean(&p.finding.saw), sure(&p.finding)),
                ),
                named("Why", &p.card.why),
                named("Fix", &p.card.fix),
            ],
        };
        let text = Paragraph::new(lines)
            .block(frame_line)
            .wrap(Wrap { trim: true });
        frame.render_widget(text, area);
    }

    /// The whole fix card, the same words as `ferrobreach fix`.
    /// Gives back its last line.
    fn draw_card(&self, frame: &mut Frame, area: Rect, line: u16) -> u16 {
        let Some(p) = self.current() else { return 0 };
        let mut lines = vec![
            Line::from(vec![
                Span::styled(p.card.severity.word(), colour(p.card.severity)),
                format!("  {}", p.card.title).bold(),
            ]),
            Line::from(clean(&p.finding.place)),
            Line::from(format!("{}: {}", sure(&p.finding), clean(&p.finding.saw)).dim()),
        ];
        if p.finding.status != Status::Open {
            let when = in_words(&p.finding.last_checked);
            lines.push(
                format!("{} on {when}", p.finding.status.word())
                    .green()
                    .into(),
            );
        }
        let mut part = |title: &'static str, text: &str| {
            lines.push(Line::default());
            lines.push(title.bold().into());
            lines.push(Line::from(text.to_string()));
        };
        part("WHY IT MATTERS", &p.card.why);
        part("THE FIX", &p.card.fix);
        for how in &p.card.how {
            lines.push(Line::default());
            lines.push(how.with.as_str().bold().into());
            lines.push(Line::from(how.step.as_str()));
            for code in how.code.as_deref().unwrap_or_default().trim_end().lines() {
                lines.push(Line::from(format!("    {code}")).cyan());
            }
        }
        for (title, text) in [
            ("WHAT MAY BREAK", &p.card.breaks),
            ("HOW TO UNDO IT", &p.card.undo),
            ("CHECK IT YOURSELF", &p.card.test),
        ] {
            lines.push(Line::default());
            lines.push(title.bold().into());
            lines.push(Line::from(text.as_str()));
        }
        lines.push(Line::default());
        lines.push(
            format!("Then: ferrobreach verify {}", p.finding.name())
                .bold()
                .into(),
        );
        let title = format!(" {} ", p.finding.name());
        let end = u16::try_from(lines.len().saturating_sub(1)).unwrap_or(u16::MAX);
        let card = Paragraph::new(lines)
            .block(Block::bordered().title(title))
            .wrap(Wrap { trim: false })
            .scroll((line.min(end), 0));
        frame.render_widget(card, area);
        end
    }
}

fn named(name: &str, text: &str) -> Line<'static> {
    Line::from(vec![format!(" {name}  ").bold(), text.to_string().into()])
}

/// The same colours as in the plain output and on the HTML page.
fn colour(severity: Severity) -> Style {
    let colour = match severity {
        Severity::Critical => Color::Magenta,
        Severity::High => Color::Red,
        Severity::Medium => Color::Yellow,
        Severity::Low => Color::Blue,
    };
    Style::new().fg(colour).bold()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_help::overview;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn press(screen: &mut Screen, keys: &str) {
        for key in keys.chars() {
            let code = match key {
                '\n' => KeyCode::Enter,
                '^' => KeyCode::Esc,
                'v' => KeyCode::Down,
                other => KeyCode::Char(other),
            };
            assert!(!screen.press(KeyEvent::new(code, KeyModifiers::NONE)));
        }
    }

    fn picture(screen: &mut Screen, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| screen.draw(frame)).unwrap();
        terminal.backend().to_string()
    }

    #[test]
    fn the_worst_problem_is_on_top_with_its_fix() {
        let mut screen = Screen::new(overview());
        let text = picture(&mut screen, 100, 30);
        let critical = text.find("FB-002").unwrap();
        assert!(critical < text.find("FB-001").unwrap());
        assert!(text.contains("2 open problems") && text.contains("Close the port"));
        assert!(!text.contains('\u{1b}'), "a hostile site can't send codes");
    }

    #[test]
    fn filters_search_and_the_card_work() {
        let mut screen = Screen::new(overview());
        press(&mut screen, "ff"); // critical, then high
        assert_eq!(screen.shown().len(), 1);
        press(&mut screen, "^/redis");
        assert_eq!(screen.shown()[0].card.id, "redis-no-password");
        press(&mut screen, "\n\n");
        let card = picture(&mut screen, 90, 60);
        assert!(card.contains("WHAT MAY BREAK") && card.contains("requirepass"));
        press(&mut screen, "\n^r");
        assert_eq!(screen.shown().len(), 1);
        assert!(picture(&mut screen, 90, 30).contains("FB-003"));
    }

    #[test]
    fn a_tiny_terminal_does_not_crash() {
        for (width, height) in [(1, 1), (10, 3), (30, 8)] {
            let mut screen = Screen::new(overview());
            picture(&mut screen, width, height);
            press(&mut screen, "\nvvv");
            picture(&mut screen, width, height);
        }
    }
}
