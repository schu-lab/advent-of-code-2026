//! Day 1 visualization: the approach as a block diagram, revealed one stage per step.
//!
//!   ① Read the file ──▶ ② Text → numbers ──▶ ③ Tally each ID ──▶ ④ Rank by tally
//!                   ▼ first three rows                  ▼ last three rows
//!   ⑤ Part 1 · multiply the top 3            ⑥ Part 2 · multiply the bottom 3
//!
//! On a small input (press `e` for the puzzle's example) every number is shown and the
//! tally is built one number at a time.

use std::time::Duration;

use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::{counts_by_frequency, parse, part1, part2};
use crate::app::Visual;

/// Registered as `visual` in this day's `DAY` (see mod.rs).
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Diagram::new(input))
}

// The six stages, in order.
const READ: usize = 0;
const PARSE: usize = 1;
const TALLY: usize = 2;
const RANK: usize = 3;
const PART1: usize = 4;
const PART2: usize = 5;

const TITLES: [&str; 6] = [
    "① Read the file",
    "② Text → numbers",
    "③ Tally each ID",
    "④ Rank by tally",
    "⑤ Part 1 · multiply the top 3",
    "⑥ Part 2 · multiply the bottom 3",
];

const EXPLAIN: [&str; 6] = [
    "The input is just text, one ID per line. To the program \"57\" is two characters, not a number yet.",
    "parse() turns each line into a real number, so they can be counted and multiplied.",
    "Go through the numbers once, adding a mark next to each ID, like a tally on a whiteboard. \
     In code the whiteboard is a HashMap: ID → count.",
    "Sort the tally from most common to least common. This one ranked list answers both parts.",
    "Part 1 wants the three MOST common IDs: take the first three rows of the ranking and multiply.",
    "Part 2 wants the three LEAST common IDs: read the same ranking from the bottom and multiply.",
];

/// Inputs with at most this many numbers are shown in full, and tallied one number per step.
const SMALL: usize = 30;
/// Numbers per row in the "Text → numbers" box.
const PER_ROW: usize = 5;

struct Diagram {
    line_count: usize,
    first_lines: Vec<String>,
    ids: Vec<u64>,
    ranked: Vec<(u64, usize)>,
    answer1: u64,
    answer2: u64,
    /// The stage being explained right now. Earlier stages stay visible.
    stage: usize,
    /// How many numbers have been tallied so far.
    tallied: usize,
}

impl Diagram {
    fn new(input: &str) -> Self {
        let ids = parse(input);
        Self {
            line_count: input.lines().count(),
            first_lines: input.lines().take(2).map(str::to_string).collect(),
            ranked: counts_by_frequency(&ids),
            answer1: part1(input),
            answer2: part2(input),
            ids,
            stage: READ,
            tallied: 0,
        }
    }

    fn small(&self) -> bool {
        self.ids.len() <= SMALL
    }

    /// "#1   57 ×6", highlighted when the current part is using that row.
    fn rank_line(&self, i: usize) -> Line<'static> {
        let (id, count) = self.ranked[i];
        let line = Line::from(format!("#{:<3} {id:>3} ×{count}", i + 1));
        let n = self.ranked.len();
        let used = (self.stage == PART1 && i < 3) || (self.stage == PART2 && i + 3 >= n);
        if used {
            line.yellow().bold()
        } else {
            line
        }
    }

    /// "57 × 43 × 76 = 186276"
    fn formula(&self, rows: impl Iterator<Item = usize>, answer: u64) -> Line<'static> {
        let ids: Vec<String> = rows.map(|i| self.ranked[i].0.to_string()).collect();
        Line::from(format!("{} = {answer}", ids.join(" × "))).yellow().bold()
    }

    /// The text inside a stage's box.
    fn body(&self, stage: usize) -> Vec<Line<'static>> {
        let n = self.ranked.len();
        match stage {
            READ => {
                let quoted: Vec<String> = self.first_lines.iter().map(|l| format!("{l:?}")).collect();
                vec![
                    Line::from("plain text").dark_gray(),
                    Line::from(format!("{} lines", self.line_count)),
                    Line::from(format!("{}, …", quoted.join(", "))),
                ]
            }
            PARSE => {
                let mut lines = vec![
                    Line::from("parse() → list of u64").dark_gray(),
                    Line::from(format!("{} numbers", self.ids.len())),
                ];
                if self.small() {
                    // Every number, with the one being tallied highlighted.
                    for (row, chunk) in self.ids.chunks(PER_ROW).enumerate() {
                        let spans: Vec<Span> = chunk
                            .iter()
                            .enumerate()
                            .map(|(col, id)| {
                                let i = row * PER_ROW + col;
                                let span = Span::from(format!("{id:>4}"));
                                if self.stage == TALLY && i + 1 == self.tallied {
                                    span.black().on_yellow()
                                } else if self.stage == TALLY && i >= self.tallied {
                                    span.dark_gray()
                                } else {
                                    span
                                }
                            })
                            .collect();
                        lines.push(Line::from(spans));
                    }
                } else {
                    let first: Vec<String> = self.ids.iter().take(3).map(u64::to_string).collect();
                    lines.push(Line::from(format!("[{}, …]", first.join(", "))));
                }
                lines
            }
            TALLY => {
                let mut lines = vec![Line::from("HashMap: ID → count").dark_gray()];
                if self.small() {
                    // Rebuild the tally from the numbers seen so far, in first-seen order.
                    let mut rows: Vec<(u64, usize)> = Vec::new();
                    for &id in &self.ids[..self.tallied] {
                        match rows.iter_mut().find(|r| r.0 == id) {
                            Some(row) => row.1 += 1,
                            None => rows.push((id, 1)),
                        }
                    }
                    let current = self.tallied.checked_sub(1).map(|i| self.ids[i]);
                    for (id, count) in rows {
                        let line = Line::from(format!("{id:>3} {:<7}{count}", "|".repeat(count)));
                        lines.push(if self.stage == TALLY && Some(id) == current {
                            line.yellow().bold()
                        } else {
                            line
                        });
                    }
                } else if let Some(&first) = self.ids.first() {
                    let count = self.ids.iter().filter(|&&id| id == first).count();
                    lines.push(Line::from(format!("{n} different IDs")));
                    lines.push(Line::from(format!("e.g. {first} → {count} marks")));
                }
                lines
            }
            RANK => {
                let mut lines = vec![Line::from("most → least common").dark_gray()];
                if self.small() {
                    lines.extend((0..n).map(|i| self.rank_line(i)));
                } else if n > 0 {
                    lines.push(self.rank_line(0));
                    lines.push(Line::from("  ⋮").dark_gray());
                    lines.push(self.rank_line(n - 1));
                }
                lines
            }
            PART1 => {
                let mut lines: Vec<Line> = (0..n.min(3)).map(|i| self.rank_line(i)).collect();
                lines.push(self.formula(0..n.min(3), self.answer1));
                lines
            }
            _ => {
                let rows = (n.saturating_sub(3)..n).rev();
                let mut lines: Vec<Line> = rows.clone().map(|i| self.rank_line(i)).collect();
                lines.push(self.formula(rows, self.answer2));
                lines
            }
        }
    }

    fn render_stage(&self, f: &mut Frame, area: Rect, i: usize, body: Vec<Line<'static>>) {
        // Current stage: yellow. Done: green. Not reached yet: grey, contents hidden.
        let (style, body) = if i == self.stage {
            (Style::new().yellow().bold(), body)
        } else if i < self.stage {
            (Style::new().green(), body)
        } else {
            (Style::new().dark_gray(), vec![Line::from("…").dark_gray()])
        };
        let block = Block::bordered()
            .border_style(style)
            .title(Line::from(TITLES[i]).style(style));
        f.render_widget(Paragraph::new(body).block(block), area);
    }

    /// Arrows into stage `i` turn green once that stage is reached.
    fn link_style(&self, i: usize) -> Style {
        if i <= self.stage {
            Style::new().green()
        } else {
            Style::new().dark_gray()
        }
    }
}

impl Visual for Diagram {
    fn step(&mut self) -> bool {
        if self.stage == TALLY && self.tallied < self.ids.len() {
            // Small input: tally one more number.
            self.tallied += 1;
        } else if self.stage < PART2 {
            self.stage += 1;
            if self.stage == TALLY && !self.small() {
                // Big input: too many numbers to animate, so tally them all at once.
                self.tallied = self.ids.len();
            }
        }
        self.stage < PART2
    }

    fn interval(&self) -> Duration {
        if self.stage == TALLY && self.tallied < self.ids.len() {
            Duration::from_millis(350)
        } else {
            Duration::from_millis(1200)
        }
    }

    fn render(&self, f: &mut Frame, area: Rect) {
        use Constraint::{Fill, Length};

        // Size each row to its tallest box so nothing gets cut off.
        let bodies: Vec<Vec<Line>> = (0..6).map(|i| self.body(i)).collect();
        let tallest = |range: std::ops::Range<usize>| {
            bodies[range].iter().map(Vec::len).max().unwrap_or(1) as u16 + 2
        };
        let [row1, links, row2, _, explain] = Layout::vertical([
            Length(tallest(READ..PART1)),
            Length(1),
            Length(tallest(PART1..6)),
            Length(1),
            Fill(1),
        ])
        .areas(area);
        let mut bodies = bodies.into_iter();

        // Row 1: four stages joined by arrows.
        let cols = Layout::horizontal([Fill(1), Length(3), Fill(1), Length(3), Fill(1), Length(3), Fill(1)])
            .split(row1);
        for i in READ..PART1 {
            self.render_stage(f, cols[i * 2], i, bodies.next().unwrap());
        }
        for i in PARSE..PART1 {
            let a = cols[i * 2 - 1];
            let mid = Rect { y: a.y + a.height / 2, height: 1, ..a };
            f.render_widget(Paragraph::new("──▶").style(self.link_style(i)), mid);
        }

        // Row 2: the ranking feeds both parts.
        let [left, right] = Layout::horizontal([Fill(1), Fill(1)]).spacing(2).areas(row2);
        let [l_link, r_link] = Layout::horizontal([Fill(1), Fill(1)]).spacing(2).areas(links);
        f.render_widget(
            Paragraph::new("▼ first three rows of the ranking")
                .alignment(Alignment::Center)
                .style(self.link_style(PART1)),
            l_link,
        );
        f.render_widget(
            Paragraph::new("▼ last three rows of the ranking")
                .alignment(Alignment::Center)
                .style(self.link_style(PART2)),
            r_link,
        );
        self.render_stage(f, left, PART1, bodies.next().unwrap());
        self.render_stage(f, right, PART2, bodies.next().unwrap());

        // What's happening right now, in words.
        let mut text = vec![
            Line::from(format!("Step {} of 6 · {}", self.stage + 1, TITLES[self.stage])).bold(),
            Line::from(EXPLAIN[self.stage]),
        ];
        if self.stage == TALLY && self.small() && self.tallied > 0 {
            let id = self.ids[self.tallied - 1];
            let count = self.ids[..self.tallied].iter().filter(|&&x| x == id).count();
            text.push(
                Line::from(format!(
                    "Number {} of {}: {id} → add a mark. {id} now has {count}.",
                    self.tallied,
                    self.ids.len()
                ))
                .yellow(),
            );
        }
        if !self.small() {
            text.push(Line::from(""));
            text.push(
                Line::from("Tip: press e to run this on the puzzle's small example and watch every number get tallied.")
                    .dark_gray(),
            );
        }
        f.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), explain);
    }
}
