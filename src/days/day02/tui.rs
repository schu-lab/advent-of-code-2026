//! Day 2 visualization: the robot on its road, plus a colour wheel that shows the distances.
//!
//!   ┌ The road ──────────────────────────────────────────────┐
//!   │ r o y g b v r o y g b v r o y …                         │
//!   │         ╰───────▲   +3                                  │
//!   └─────────────────────────────────────────────────────────┘
//!   ┌ The wheel ─────┐ ┌ Part 1 ───────────┐ ┌ Part 2 ──────────┐
//!   │      r 6       │ │ program, in order │ │ letters left      │
//!   │  v 5     o 1   │ │ o b b v b         │ │ new order         │
//!   │  b 4     y 2   │ │ total 16          │ │ total 25          │
//!   │      g 3       │ └───────────────────┘ └───────────────────┘
//!   └────────────────┘
//!
//! Steps: intro → part 1, one instruction per step → count the letters → part 2, one pick per
//! step → both answers. On your (long) input the moves go by in batches.

use std::time::Duration;

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::{distance, parse, rearrange, tally, COLOURS};
use crate::app::Visual;

/// Registered as `visual` in this day's `DAY` (see mod.rs).
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Diagram::new(input))
}

/// Programs with at most this many letters go one instruction per step and are shown in full.
const SMALL: usize = 30;
/// Longer programs are split into about this many steps per part.
const STEPS_PER_PART: usize = 60;

const NAMES: [&str; 6] = ["red", "orange", "yellow", "green", "blue", "violet"];

/// Terminal colour for each waypoint colour. Basic terminals have no orange, so we use
/// colour 208 from the 256-colour palette.
fn colour(c: u64) -> Color {
    match c {
        0 => Color::Red,
        1 => Color::Indexed(208),
        2 => Color::Yellow,
        3 => Color::Green,
        4 => Color::LightBlue,
        _ => Color::Magenta,
    }
}

fn letter(c: u64) -> char {
    COLOURS[c as usize] as char
}

/// A colour's letter, drawn in that colour.
fn letter_span(c: u64) -> Span<'static> {
    Span::styled(letter(c).to_string(), Style::new().fg(colour(c)))
}

/// Where we are in the explanation. `PartialOrd` lets us write `phase > Phase::Part1`.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Phase {
    Intro,
    Part1,
    Tally,
    Part2,
    Done,
}

/// One trip along the road: a program, and where the robot is after each instruction.
struct Route {
    program: Vec<u64>,
    /// `positions[k]` = how far along the road the robot is after `k` instructions.
    /// `positions[0]` is 0 (the starting red waypoint). Waypoint `p` has colour `p % 6`.
    positions: Vec<u64>,
}

impl Route {
    fn new(program: Vec<u64>) -> Self {
        let mut positions = vec![0];
        let mut here = 0;
        for &target in &program {
            let last = positions[positions.len() - 1];
            positions.push(last + distance(here, target));
            here = target;
        }
        Self { program, positions }
    }

    /// Colour the robot is standing on after `k` instructions.
    fn colour_after(&self, k: usize) -> u64 {
        self.positions[k] % 6
    }

    /// How far instruction number `k` (counting from 1) moved the robot.
    fn moved(&self, k: usize) -> u64 {
        self.positions[k] - self.positions[k - 1]
    }
}

struct Diagram {
    part1: Route,
    part2: Route,
    /// How many of each colour the program has. Part 2 starts from this tally.
    counts: [u64; 6],
    phase: Phase,
    /// How many instructions of the current part have been carried out.
    done: usize,
    /// Instructions per step: 1 for small programs, more for long ones.
    chunk: usize,
}

impl Diagram {
    fn new(input: &str) -> Self {
        let program = parse(input);
        let n = program.len();
        Self {
            counts: tally(&program),
            part2: Route::new(rearrange(&program)),
            part1: Route::new(program),
            phase: Phase::Intro,
            done: 0,
            chunk: if n <= SMALL { 1 } else { n.div_ceil(STEPS_PER_PART) },
        }
    }

    fn len(&self) -> usize {
        self.part1.program.len()
    }

    fn small(&self) -> bool {
        self.len() <= SMALL
    }

    /// The route on screen right now, and how far along it we are.
    fn route(&self) -> (&Route, usize) {
        match self.phase {
            Phase::Intro => (&self.part1, 0),
            Phase::Part1 => (&self.part1, self.done),
            Phase::Tally => (&self.part2, 0),
            Phase::Part2 | Phase::Done => (&self.part2, self.done),
        }
    }

    /// Part 2 letters still unused after `k` picks.
    fn left_after(&self, k: usize) -> [u64; 6] {
        let mut left = self.counts;
        for &c in &self.part2.program[..k] {
            left[c as usize] -= 1;
        }
        left
    }

    /// Part 2's search for move `k`: the colours checked and found empty, going backwards
    /// from where the robot stood, before it found the one it took.
    fn skipped(&self, k: usize) -> Vec<u64> {
        let here = self.part2.colour_after(k - 1);
        let target = self.part2.colour_after(k);
        let left = self.left_after(k - 1);
        (0..6)
            .map(|back| (here + 6 - back) % 6)
            .take_while(|&c| c != target)
            .filter(|&c| left[c as usize] == 0)
            .collect()
    }

    // ---------------------------------------------------------------- the road

    fn render_road(&self, f: &mut Frame, area: Rect) {
        let (route, k) = self.route();
        let pos = route.positions[k] as usize;
        let prev = if k > 0 { route.positions[k - 1] as usize } else { pos };

        let block = Block::bordered().title(format!(
            " The road · robot is {pos} waypoints along, on {} ",
            NAMES[pos % 6]
        ));
        let inner = block.inner(area);
        f.render_widget(block, area);

        // Each waypoint takes two columns ("r ") so the letters aren't crammed together.
        // Show a window of the endless road that contains the last move.
        let cells = (inner.width as usize / 2).max(8);
        let mut start = prev.saturating_sub(4);
        if pos + 2 >= start + cells {
            start = pos + 3 - cells;
        }
        let window = start..start + cells;

        let road: Vec<Span> = window
            .clone()
            .flat_map(|p| {
                let mut s = letter_span((p % 6) as u64);
                if p == pos {
                    s = s.reversed().bold(); // the robot
                } else if p < pos && p > prev {
                    s = s.dim(); // passed over on this move
                }
                [s, Span::from(" ")]
            })
            .collect();
        let path: String = window
            .clone()
            .map(|p| match p {
                _ if p == pos => "▲ ",
                _ if p == prev => "╰─",
                _ if p > prev && p < pos => "──",
                _ => "  ",
            })
            .collect();
        let label = if k > 0 {
            let indent = (prev.saturating_sub(start)) * 2;
            format!("{:indent$}moved {}", "", route.moved(k))
        } else {
            format!("{:w$}start", "", w = (pos - start) * 2)
        };
        let lines = vec![
            Line::from(road),
            Line::from(path).yellow(),
            Line::from(label).yellow(),
        ];
        f.render_widget(Paragraph::new(lines), inner);
    }

    // ---------------------------------------------------------------- the wheel

    /// What the wheel should show: the colour the robot moved from, the colour it moved to,
    /// and (part 2 only) how many letters of each colour were left to pick from.
    fn wheel_state(&self) -> (u64, Option<u64>, Option<[u64; 6]>) {
        let (route, k) = self.route();
        let counts = match self.phase {
            Phase::Tally => Some(self.counts),
            Phase::Part2 | Phase::Done => Some(self.left_after(k.saturating_sub(1))),
            _ => None,
        };
        if k == 0 || self.phase == Phase::Done {
            let left = (self.phase == Phase::Done).then(|| self.left_after(k));
            (route.colour_after(k), None, left.or(counts))
        } else {
            (route.colour_after(k - 1), Some(route.colour_after(k)), counts)
        }
    }

    fn wheel_lines(&self) -> Vec<Line<'static>> {
        let (here, target, counts) = self.wheel_state();
        let skipped = match (self.phase, target) {
            (Phase::Part2, Some(_)) => self.skipped(self.done),
            _ => vec![],
        };

        // One spot on the wheel: "●r 6 ×3". ● marks where the robot is standing.
        const W: usize = 11;
        let entry = |c: u64| -> Span<'static> {
            let marker = if c == here { "●" } else { " " };
            let count = counts.map(|n| format!(" ×{}", n[c as usize])).unwrap_or_default();
            let text = format!("{marker}{} {}{count}", letter(c), distance(here, c));
            let mut s = Span::styled(format!("{text:^W$}"), Style::new().fg(colour(c)));
            if Some(c) == target {
                s = s.reversed().bold();
            } else if skipped.contains(&c) {
                s = s.dark_gray().crossed_out();
            } else if counts.is_some_and(|n| n[c as usize] == 0) {
                s = s.dark_gray();
            }
            s
        };
        let blank = || Span::from(" ".repeat(W));
        let middle = |s: &str| Span::from(format!("{s:^W$}")).dark_gray();

        let mut lines = vec![
            Line::from(format!("standing on ● {}", NAMES[here as usize])),
            Line::from("number = how far ahead").dark_gray(),
        ];
        if counts.is_some() {
            lines.push(Line::from("×n = letters left").dark_gray());
        }
        lines.push(Line::from(""));
        // r o y g b v run clockwise, just like the road runs forward.
        lines.push(Line::from(vec![blank(), entry(0), blank()]));
        lines.push(Line::from(vec![entry(5), middle("↻"), entry(1)]));
        lines.push(Line::from(vec![entry(4), middle("forward"), entry(2)]));
        lines.push(Line::from(vec![blank(), entry(3), blank()]));
        lines
    }

    // ---------------------------------------------------------------- the two parts

    /// The program as coloured letters: done ones bright, the latest reversed, the rest grey.
    fn program_line(program: &[u64], done: usize) -> Line<'static> {
        let spans: Vec<Span> = program
            .iter()
            .enumerate()
            .flat_map(|(i, &c)| {
                let mut s = letter_span(c);
                if i + 1 == done {
                    s = s.reversed().bold();
                } else if i >= done {
                    s = s.dark_gray();
                }
                [s, Span::from(" ")]
            })
            .collect();
        Line::from(spans)
    }

    /// "1 + 3 + 6 = 10": the moves so far, small programs only.
    fn sum_line(route: &Route, done: usize) -> Line<'static> {
        let moves: Vec<String> = (1..=done).map(|k| route.moved(k).to_string()).collect();
        let total = route.positions[done];
        if moves.is_empty() {
            Line::from("total 0")
        } else {
            Line::from(format!("{} = {total}", moves.join(" + ")))
        }
    }

    fn part1_lines(&self) -> Vec<Line<'static>> {
        let done = match self.phase {
            Phase::Part1 => self.done,
            _ => self.len(),
        };
        let mut lines = vec![Line::from("the program, in order").dark_gray()];
        if self.small() {
            lines.push(Self::program_line(&self.part1.program, done));
            lines.push(Self::sum_line(&self.part1, done));
        } else {
            lines.push(Line::from(format!("instruction {done} of {}", self.len())));
            lines.push(Line::from(format!("total so far {}", self.part1.positions[done])));
        }
        if done == self.len() {
            lines.push(Line::from(format!("answer {}", self.part1.positions[done])).yellow().bold());
        }
        lines
    }

    /// "r×2 b×2 y×2": a run of the same letter written once with a count.
    fn runs_line(program: &[u64]) -> Line<'static> {
        let mut spans = vec![];
        // `chunk_by` splits a slice wherever the closure says two neighbours differ.
        for run in program.chunk_by(|a, b| a == b) {
            spans.push(letter_span(run[0]));
            spans.push(Span::from(format!("×{}  ", run.len())));
        }
        Line::from(spans)
    }

    fn part2_lines(&self) -> Vec<Line<'static>> {
        let done = match self.phase {
            Phase::Tally => 0,
            _ => self.done,
        };
        let left = self.left_after(done);
        let mut left_spans = vec![Span::from("left ").dark_gray()];
        for c in 0..6 {
            let mut s = letter_span(c);
            if left[c as usize] == 0 {
                s = s.dark_gray();
            }
            left_spans.push(s);
            left_spans.push(Span::from(format!("×{} ", left[c as usize])));
        }

        let picked = &self.part2.program[..done];
        let mut lines = vec![Line::from(left_spans), Line::from("new order").dark_gray()];
        if self.small() {
            lines.push(Self::program_line(&self.part2.program[..done], done));
            lines.push(Self::sum_line(&self.part2, done));
        } else {
            lines.push(Self::runs_line(picked));
            lines.push(Line::from(format!("total so far {}", self.part2.positions[done])));
        }
        if done == self.len() && self.phase >= Phase::Part2 {
            lines.push(Line::from(format!("answer {}", self.part2.positions[done])).yellow().bold());
        }
        lines
    }

    fn render_box(&self, f: &mut Frame, area: Rect, title: &str, owner: Phase, body: Vec<Line<'static>>) {
        // Current: yellow. Done: green. Not reached yet: grey, contents hidden.
        // Part 2's box starts at the Tally phase, so "current" covers both of those.
        let current = self.phase == owner || (owner == Phase::Part2 && self.phase == Phase::Tally);
        let (style, body) = if current {
            (Style::new().yellow().bold(), body)
        } else if self.phase > owner {
            (Style::new().green(), body)
        } else {
            (Style::new().dark_gray(), vec![Line::from("…").dark_gray()])
        };
        let block = Block::bordered()
            .border_style(style)
            .title(Line::from(title.to_string()).style(style));
        f.render_widget(Paragraph::new(body).wrap(Wrap { trim: false }).block(block), area);
    }

    // ---------------------------------------------------------------- the words

    fn explanation(&self) -> Vec<Line<'static>> {
        let name = |c: u64| NAMES[c as usize];
        let n = self.len();
        let mut text = match self.phase {
            Phase::Intro => vec![
                Line::from("The idea").bold(),
                Line::from(
                    "The road repeats r o y g b v forever, so the robot never needs the whole road, \
                     only the colour it is standing on. Put the six colours on a wheel: driving \
                     forward along the road is going clockwise around the wheel.",
                ),
                Line::from(
                    "The number next to each colour is how far ahead its next waypoint is. The \
                     robot's own colour is 6, a full lap, because it must go to the NEXT one. \
                     In code: distance(from, to).",
                ),
            ],
            Phase::Part1 => vec![
                Line::from("Part 1 · follow the program in order").bold(),
                Line::from("For each letter: look up its distance on the wheel, add it to the total, move there."),
            ],
            Phase::Tally => vec![
                Line::from("Part 2 · count the letters").bold(),
                Line::from(
                    "Part 2 is allowed to reorder the program, so the order no longer matters, only \
                     how many of each letter there are. Count them: the ×n on the wheel. In code: tally().",
                ),
            ],
            Phase::Part2 => vec![
                Line::from("Part 2 · always take the furthest move").bold(),
                Line::from(
                    "Furthest is your own colour (6), then one colour back (5), two back (4)… So check \
                     the wheel going BACKWARDS from where you stand, and take the first colour that \
                     still has letters left. In code: rearrange().",
                ),
            ],
            Phase::Done => vec![
                Line::from(format!(
                    "Part 1: {}   Part 2: {}",
                    self.part1.positions[n], self.part2.positions[n]
                ))
                .yellow()
                .bold(),
                Line::from(
                    "Notice the new order: all the r's, then all the v's, b's, g's, y's, o's. Once \
                     a colour runs out it can never come back, so the robot just goes once around the \
                     wheel backwards, using up each colour in turn.",
                ),
            ],
        };

        // What the latest step did, in words.
        let (route, k) = self.route();
        if k > 0 && matches!(self.phase, Phase::Part1 | Phase::Part2) {
            text.push(Line::from(""));
            let (from, to) = (route.colour_after(k - 1), route.colour_after(k));
            let what = if self.chunk > 1 {
                format!("Instructions {}–{k} of {n} (fast-forwarding {} at a time). Last one: ", k + 1 - self.chunk.min(k), self.chunk)
            } else {
                format!("Instruction {k} of {n}: ")
            };
            let mut line = format!(
                "{what}{} → from {} the next {} is {} ahead. Total {}.",
                letter(to),
                name(from),
                name(to),
                route.moved(k),
                route.positions[k]
            );
            if self.phase == Phase::Part2 {
                let skipped = self.skipped(k);
                if !skipped.is_empty() {
                    let s: Vec<String> = skipped.iter().map(|&c| letter(c).to_string()).collect();
                    line = format!("{line} (Skipped {}: none left.)", s.join(", "));
                }
            }
            text.push(Line::from(line).yellow());
        }

        if !self.small() {
            text.push(Line::from(""));
            text.push(
                Line::from("Tip: press e for the puzzle's example, obbvb, and watch every single move.")
                    .dark_gray(),
            );
        }
        text
    }
}

impl Visual for Diagram {
    fn step(&mut self) -> bool {
        let n = self.len();
        match self.phase {
            Phase::Intro => {
                self.phase = Phase::Part1;
                self.done = self.chunk.min(n);
            }
            Phase::Part1 | Phase::Part2 if self.done < n => {
                self.done = (self.done + self.chunk).min(n);
            }
            Phase::Part1 => {
                self.phase = Phase::Tally;
                self.done = 0;
            }
            Phase::Tally => {
                self.phase = Phase::Part2;
                self.done = self.chunk.min(n);
            }
            Phase::Part2 => self.phase = Phase::Done,
            Phase::Done => {}
        }
        self.phase != Phase::Done
    }

    fn interval(&self) -> Duration {
        match self.phase {
            Phase::Part1 | Phase::Part2 if self.done < self.len() => {
                Duration::from_millis(if self.small() { 900 } else { 80 })
            }
            _ => Duration::from_millis(2500),
        }
    }

    fn render(&self, f: &mut Frame, area: Rect) {
        use Constraint::{Fill, Length};

        let wheel = self.wheel_lines();
        let [road, middle, explain] =
            Layout::vertical([Length(5), Length(wheel.len() as u16 + 2), Fill(1)]).areas(area);
        self.render_road(f, road);

        let [wheel_area, p1, p2] = Layout::horizontal([Length(3 * 11 + 2), Fill(1), Fill(1)]).areas(middle);
        let wheel_title = Line::from(" The wheel ");
        f.render_widget(Paragraph::new(wheel).block(Block::bordered().title(wheel_title)), wheel_area);
        self.render_box(f, p1, " Part 1 · in order ", Phase::Part1, self.part1_lines());
        self.render_box(f, p2, " Part 2 · furthest first ", Phase::Part2, self.part2_lines());

        let explain = explain.inner(ratatui::layout::Margin::new(1, 1));
        f.render_widget(Paragraph::new(self.explanation()).wrap(Wrap { trim: true }), explain);
    }
}
