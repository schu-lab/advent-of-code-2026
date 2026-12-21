//! Day 3 visualization: the map, with each edge being tried drawn on top of it.
//!
//!   ┌ The map ─────────────┐ ┌ Part 1 · level edges ──────────┐
//!   │ #•••#   #   ·   #    │ │ edges tried 4 of 9              │
//!   │ •   •                │ │ squares found 2                 │
//!   │ #•••#   #   ·   #    │ └─────────────────────────────────┘
//!   │                      │ ┌ Part 2 · any angle ────────────┐
//!   │ #   ·   #   ·   #    │ │ …                               │
//!   └──────────────────────┘ └─────────────────────────────────┘
//!   The idea, and what the latest edge found, in words.
//!
//! Steps: intro → part 1, one edge per step → part 2, one edge per step → both answers.
//! On your (big) input only the edges that made a square are shown, a batch per step, and
//! the map scrolls to follow them.

use std::collections::HashSet;
use std::time::Duration;

use ratatui::{
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::{checks, is_tree, parse, tree_positions, Check, Pos, Rule};
use crate::app::Visual;

/// Registered as `visual` in this day's `DAY` (see mod.rs).
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Diagram::new(input))
}

/// Maps where part 2 tries at most this many edges are shown one edge per step.
const SMALL: usize = 60;
/// On bigger maps, each part is split into about this many steps.
const STEPS_PER_PART: usize = 60;

/// Where we are in the explanation. `PartialOrd` lets us write `phase > Phase::Part1`.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Phase {
    Intro,
    Part1,
    Part2,
    Done,
}

/// One edge as the diagram shows it, with the running totals up to and including it.
struct Shown {
    check: Check,
    tried: usize,
    found: usize,
}

/// Everything one part did.
struct Run {
    /// Small maps: every edge tried. Big maps: only the edges that made a square.
    shown: Vec<Shown>,
    /// Totals for the whole part.
    tried: usize,
    found: usize,
}

impl Run {
    fn new(grid: &[Vec<bool>], trees: &[Pos], rule: Rule, keep_all: bool) -> Self {
        let mut shown = vec![];
        let (mut tried, mut found) = (0, 0);
        for check in checks(grid, trees, rule) {
            tried += 1;
            if check.found {
                found += 1;
            }
            if keep_all || check.found {
                shown.push(Shown { check, tried, found });
            }
        }
        Self { shown, tried, found }
    }

    /// (edges tried, squares found) once the first `k` shown edges are done.
    fn totals(&self, k: usize) -> (usize, usize) {
        if k == self.shown.len() {
            (self.tried, self.found) // the end, including any edges after the last square
        } else if k == 0 {
            (0, 0)
        } else {
            (self.shown[k - 1].tried, self.shown[k - 1].found)
        }
    }
}

/// "2 right, 1 down": a step on the map in words. `(down, right)`; negative means up / left.
fn step_words(down: i64, right: i64) -> String {
    let mut parts = vec![];
    if right != 0 {
        parts.push(format!("{} {}", right.abs(), if right > 0 { "right" } else { "left" }));
    }
    if down != 0 {
        parts.push(format!("{} {}", down.abs(), if down > 0 { "down" } else { "up" }));
    }
    parts.join(", ")
}

fn pos_words((r, c): Pos) -> String {
    format!("(row {r}, col {c})")
}

struct Diagram {
    grid: Vec<Vec<bool>>,
    rows: usize,
    cols: usize,
    /// True when every edge is shown, one per step.
    small: bool,
    /// Part 1, then part 2.
    runs: [Run; 2],
    phase: Phase,
    /// How many of the current part's shown edges are done.
    done: usize,
}

impl Diagram {
    fn new(input: &str) -> Self {
        let grid = parse(input);
        let trees = tree_positions(&grid);
        // Part 2 tries the most edges, so it decides whether we can show them all.
        let small = checks(&grid, &trees, Rule::AnyAngle).count() <= SMALL;
        let runs = [
            Run::new(&grid, &trees, Rule::Level, small),
            Run::new(&grid, &trees, Rule::AnyAngle, small),
        ];
        Self {
            rows: grid.len(),
            cols: grid.first().map_or(0, |l| l.len()),
            grid,
            small,
            runs,
            phase: Phase::Intro,
            done: 0,
        }
    }

    /// The run on screen right now (part 1 or part 2), if any.
    fn run(&self) -> Option<&Run> {
        match self.phase {
            Phase::Intro => None,
            Phase::Part1 => Some(&self.runs[0]),
            Phase::Part2 | Phase::Done => Some(&self.runs[1]),
        }
    }

    /// Shown edges per step in the current part.
    fn chunk(&self) -> usize {
        match self.run() {
            Some(run) if !self.small => run.shown.len().div_ceil(STEPS_PER_PART).max(1),
            _ => 1,
        }
    }

    /// The edge tried in the latest step, if we're in the middle of a part.
    fn latest(&self) -> Option<&Shown> {
        match (self.phase, self.run()) {
            (Phase::Part1 | Phase::Part2, Some(run)) if self.done > 0 => Some(&run.shown[self.done - 1]),
            _ => None,
        }
    }

    /// Corners of every square the current part has found so far.
    fn found_corners(&self) -> HashSet<Pos> {
        let Some(run) = self.run() else { return HashSet::new() };
        run.shown[..self.done]
            .iter()
            .filter(|s| s.check.found)
            .flat_map(|s| s.check.corners)
            .collect()
    }

    /// Screen columns and rows per map cell. Small maps get blown up so they're easy to see.
    /// (Terminal cells are about twice as tall as wide, so 2 columns per row looks square.)
    fn cell_size(&self) -> (usize, usize) {
        if self.rows <= 12 && self.cols <= 20 {
            (4, 2)
        } else {
            (2, 1)
        }
    }

    // ---------------------------------------------------------------- the map

    fn render_map(&self, f: &mut Frame, area: Rect) {
        let (cw, ch) = self.cell_size();
        let inner = area.inner(Margin::new(1, 1));
        // How many map rows and columns fit on screen.
        let vr = (inner.height as usize / ch).clamp(1, self.rows.max(1));
        let vc = (inner.width as usize / cw).clamp(1, self.cols.max(1));

        // Scroll so the latest edge is in the middle (big maps only; small ones fit entirely).
        let latest = self.latest();
        let (mid_r, mid_c) = latest.map_or((0, 0), |s| {
            let c = s.check.corners;
            ((c.iter().map(|p| p.0).sum::<i64>() / 4), (c.iter().map(|p| p.1).sum::<i64>() / 4))
        });
        let r0 = (mid_r - vr as i64 / 2).clamp(0, (self.rows - vr) as i64);
        let c0 = (mid_c - vc as i64 / 2).clamp(0, (self.cols - vc) as i64);

        // Paint into a buffer of (character, style), one per screen cell, then turn it into text.
        let (w, h) = (vc * cw, vr * ch);
        let mut buf = vec![vec![(' ', Style::new()); w]; h];
        // Map position -> screen spot, or None if it's outside the window.
        let screen = |(r, c): Pos| -> Option<(usize, usize)> {
            let (y, x) = ((r - r0) * ch as i64, (c - c0) * cw as i64);
            (y >= 0 && x >= 0 && (y as usize) < h && (x as usize) < w).then_some((y as usize, x as usize))
        };

        // 1. The trees and the ground.
        for r in r0..r0 + vr as i64 {
            for c in c0..c0 + vc as i64 {
                if let Some((y, x)) = screen((r, c)) {
                    buf[y][x] = if is_tree(&self.grid, (r, c)) {
                        ('#', Style::new().fg(Color::Green))
                    } else {
                        ('·', Style::new().dark_gray())
                    };
                }
            }
        }

        // 2. Trees that are corners of a square found so far.
        for pos in self.found_corners() {
            if let Some((y, x)) = screen(pos) {
                buf[y][x].1 = Style::new().light_green().bold();
            }
        }

        // 3. The square being tried: its outline, then its corners on top.
        if let Some(s) = latest {
            let corners = s.check.corners;
            let side = if s.check.found { Color::LightGreen } else { Color::Red };
            for i in 0..4 {
                let colour = if i == 0 { Color::Yellow } else { side }; // edge 0 is p → q
                let (a, b) = (corners[i], corners[(i + 1) % 4]);
                // Dots along the line from a to b, in screen units so diagonals look right.
                let (ay, ax) = ((a.0 - r0) as f64 * ch as f64, (a.1 - c0) as f64 * cw as f64);
                let (by, bx) = ((b.0 - r0) as f64 * ch as f64, (b.1 - c0) as f64 * cw as f64);
                let n = (by - ay).abs().max((bx - ax).abs()) as usize;
                for k in 1..n {
                    let t = k as f64 / n as f64;
                    let (y, x) = ((ay + (by - ay) * t).round(), (ax + (bx - ax) * t).round());
                    if y < 0.0 || x < 0.0 || y as usize >= h || x as usize >= w {
                        continue;
                    }
                    let cell = &mut buf[y as usize][x as usize];
                    if cell.0 == ' ' || cell.0 == '·' {
                        *cell = ('•', Style::new().fg(colour));
                    }
                }
            }
            for (i, &pos) in corners.iter().enumerate() {
                let Some((y, x)) = screen(pos) else { continue };
                buf[y][x] = if i < 2 {
                    ('#', Style::new().black().on_yellow().bold()) // the two trees we picked
                } else if is_tree(&self.grid, pos) {
                    ('#', Style::new().black().on_light_green().bold())
                } else {
                    ('✗', Style::new().red().bold())
                };
            }
        }

        let lines: Vec<Line> = buf
            .into_iter()
            .map(|row| Line::from(row.into_iter().map(|(c, s)| Span::styled(c.to_string(), s)).collect::<Vec<_>>()))
            .collect();

        let title = if vr < self.rows || vc < self.cols {
            format!(
                " The map · rows {}–{} of {} · cols {}–{} of {} ",
                r0,
                r0 + vr as i64 - 1,
                self.rows,
                c0,
                c0 + vc as i64 - 1,
                self.cols
            )
        } else {
            format!(" The map · {} × {} ", self.rows, self.cols)
        };
        f.render_widget(Paragraph::new(lines).block(Block::bordered().title(title)), area);
    }

    // ---------------------------------------------------------------- the two parts

    fn part_lines(&self, part: usize) -> Vec<Line<'static>> {
        let run = &self.runs[part];
        let done = match (part, self.phase) {
            (0, Phase::Part1) | (1, Phase::Part2) => self.done,
            _ => run.shown.len(), // a finished part
        };
        let (tried, found) = run.totals(done);
        let rule = if part == 0 {
            "edges: level, left tree → right tree"
        } else {
            "edges: pointing right, level or downhill"
        };
        let mut lines = vec![
            Line::from(rule).dark_gray(),
            Line::from(format!("edges tried {tried} of {}", run.tried)),
            Line::from(format!("squares found {found}")),
        ];
        if done == run.shown.len() {
            lines.push(Line::from(format!("answer {}", run.found)).yellow().bold());
        }
        lines
    }

    fn render_box(&self, f: &mut Frame, area: Rect, title: &str, owner: Phase, part: usize) {
        // Current: yellow. Done: green. Not reached yet: grey, contents hidden.
        let (style, body) = if self.phase == owner {
            (Style::new().yellow().bold(), self.part_lines(part))
        } else if self.phase > owner {
            (Style::new().green(), self.part_lines(part))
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
        let mut text = match self.phase {
            Phase::Intro => vec![
                Line::from("The idea").bold(),
                Line::from(
                    "A square is decided by just one of its edges. Pick two trees: that's an edge. \
                     Turn the step between them a quarter turn and take that step from both trees: \
                     that's where the other two corners must be. If they're both trees, it's a square. \
                     In code: square_from_edge().",
                ),
                Line::from(
                    "A square has four edges, so if we tried every pair of trees we'd find each square \
                     four times. Instead each part only tries edges that point one particular way, and \
                     every square has exactly one edge like that. In code: Rule.",
                ),
            ],
            Phase::Part1 => vec![
                Line::from("Part 1 · only level edges").bold(),
                Line::from(
                    "Try every pair of trees in the same row, left one first. A quarter turn of \
                     \"N right\" is \"N down\", so the square hangs straight down: look the same \
                     distance below both trees.",
                ),
            ],
            Phase::Part2 => vec![
                Line::from("Part 2 · edges at any angle").bold(),
                Line::from(
                    "Now the edge may slope. Try every pair where the second tree is to the right of \
                     the first, and level with it or lower. A quarter turn of \"3 right, 1 down\" is \
                     \"1 left, 3 down\". It's the same rule as part 1: part 1 just stuck to level edges.",
                ),
            ],
            Phase::Done => vec![
                Line::from(format!("Part 1: {}   Part 2: {}", self.runs[0].found, self.runs[1].found))
                    .yellow()
                    .bold(),
                Line::from(
                    "Part 2's count includes all of part 1's squares: a square that isn't tilted is \
                     still a square, and its top edge is one of the edges part 2 tries.",
                ),
            ],
        };

        // What the latest step did, in words.
        if let Some(s) = self.latest() {
            text.push(Line::from(""));
            let [p, q, c, d] = s.check.corners;
            if self.small {
                let corner = |pos: Pos| {
                    let what = if is_tree(&self.grid, pos) {
                        "a tree"
                    } else if pos.0 < 0 || pos.1 < 0 || pos.0 >= self.rows as i64 || pos.1 >= self.cols as i64 {
                        "off the map"
                    } else {
                        "no tree"
                    };
                    format!("{} {what}", pos_words(pos))
                };
                let result = if s.check.found {
                    format!("Square number {}!", s.found)
                } else {
                    "Not a square.".to_string()
                };
                text.push(
                    Line::from(format!(
                        "Edge {} of {}: trees at {} and {}, a step of {}. Turned a quarter turn: {}. \
                         The other corners: {} and {}. {result}",
                        s.tried,
                        self.run().map_or(0, |r| r.tried),
                        pos_words(p),
                        pos_words(q),
                        step_words(q.0 - p.0, q.1 - p.1),
                        step_words(c.0 - q.0, c.1 - q.1),
                        corner(d),
                        corner(c),
                    ))
                    .yellow(),
                );
            } else {
                text.push(
                    Line::from(format!(
                        "{} edges tried so far (fast-forwarding about {} squares a step). Latest square: \
                         {}, {}, {}, {}.",
                        s.tried,
                        self.chunk(),
                        pos_words(p),
                        pos_words(q),
                        pos_words(c),
                        pos_words(d)
                    ))
                    .yellow(),
                );
            }
        }

        if !self.small {
            text.push(Line::from(""));
            text.push(
                Line::from("Tip: press e for the puzzle's example and watch every single edge being tried.")
                    .dark_gray(),
            );
        }
        text
    }
}

impl Visual for Diagram {
    fn step(&mut self) -> bool {
        let len = |d: &Self| d.run().map_or(0, |r| r.shown.len());
        match self.phase {
            Phase::Intro => {
                self.phase = Phase::Part1;
                self.done = self.chunk().min(len(self));
            }
            Phase::Part1 | Phase::Part2 if self.done < len(self) => {
                self.done = (self.done + self.chunk()).min(len(self));
            }
            Phase::Part1 => {
                self.phase = Phase::Part2;
                self.done = self.chunk().min(len(self));
            }
            Phase::Part2 => self.phase = Phase::Done,
            Phase::Done => {}
        }
        self.phase != Phase::Done
    }

    fn interval(&self) -> Duration {
        match self.phase {
            Phase::Part1 | Phase::Part2 if self.done < self.run().map_or(0, |r| r.shown.len()) => {
                Duration::from_millis(if self.small { 1200 } else { 120 })
            }
            _ => Duration::from_millis(3000),
        }
    }

    fn render(&self, f: &mut Frame, area: Rect) {
        use Constraint::{Fill, Length};

        let (cw, ch) = self.cell_size();
        // The map gets as much room as it needs, up to two thirds of the width, leaving at
        // least 8 rows for the words underneath.
        let map_w = ((self.cols * cw) as u16 + 2).min(area.width * 2 / 3);
        let map_h = ((self.rows * ch) as u16 + 2).clamp(10, area.height.saturating_sub(8).max(10));
        let [top, explain] = Layout::vertical([Length(map_h), Fill(1)]).areas(area);
        let [map, boxes] = Layout::horizontal([Length(map_w), Fill(1)]).areas(top);
        self.render_map(f, map);

        let [p1, p2] = Layout::vertical([Fill(1), Fill(1)]).areas(boxes);
        self.render_box(f, p1, " Part 1 · level edges ", Phase::Part1, 0);
        self.render_box(f, p2, " Part 2 · any angle ", Phase::Part2, 1);

        let explain = explain.inner(Margin::new(1, 1));
        f.render_widget(Paragraph::new(self.explanation()).wrap(Wrap { trim: true }), explain);
    }
}
