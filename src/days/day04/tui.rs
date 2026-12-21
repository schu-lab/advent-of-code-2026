//! Day 4 visualization: each length being tried, with the barcode written in rows.
//!
//!   ┌ Barcode 3 of 6 · trying 4 ─────────┐ ┌ Part 1 · each line on its own ─┐
//!   │  o ? ? v ? ? ? y                   │ │ barcodes done 2 of 6           │
//!   │ Written in rows of 4:              │ │ instructions 3 + 2 = 5         │
//!   │    1 │ o  ?  ?  v                  │ └────────────────────────────────┘
//!   │    5 │ ?  ?  ? [y]                 │ ┌ Part 2 · one long barcode ─────┐
//!   │    ⇒ │ o  ·  ·  v                  │ │ …                              │
//!   │                ✗                   │ └────────────────────────────────┘
//!   └────────────────────────────────────┘
//!   The idea, and what the latest try found, in words.
//!
//! Why rows? With p instructions, colour i comes from instruction i % p. Written in rows of
//! p, everything in one column comes from the same instruction, so a column must not hold
//! two different colours. The bottom row (⇒) is the instruction list itself.
//!
//! Steps: intro → part 1, one try per step → part 2, one try per step → both answers.
//! On your (big) input the tries are fast-forwarded in batches, and the rows scroll to the
//! clash.

use std::time::Duration;

use ratatui::{
    layout::{Constraint, Layout, Margin, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::{colour, instructions, parse, tries, Try};
use crate::app::Visual;

/// Registered as `visual` in this day's `DAY` (see mod.rs).
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Diagram::new(input))
}

/// Inputs where both parts together try at most this many lengths are shown one try per step.
const SMALL: usize = 60;
/// On bigger inputs, each part is split into about this many steps.
const STEPS_PER_PART: usize = 60;

/// Where we are in the explanation. `PartialOrd` lets us write `phase > Phase::Part1`.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Phase {
    Intro,
    Part1,
    Part2,
    Done,
}

/// One try as the diagram shows it, with the running totals up to and including it.
struct Shown {
    /// Which barcode (always 0 in part 2: there's only one).
    barcode: usize,
    t: Try,
    /// Barcodes finished so far, and the instructions they needed in total.
    finished: usize,
    total: usize,
}

/// Everything one part did.
struct Run {
    shown: Vec<Shown>,
    /// Each barcode's answer, in order.
    answers: Vec<usize>,
}

impl Run {
    fn new(barcodes: &[&[u8]]) -> Self {
        let (mut shown, mut answers) = (vec![], vec![]);
        let mut total = 0;
        for (i, b) in barcodes.iter().enumerate() {
            for t in tries(b) {
                if t.clash.is_none() {
                    total += t.p;
                    answers.push(t.p);
                }
                shown.push(Shown { barcode: i, t, finished: answers.len(), total });
            }
        }
        Self { shown, answers }
    }

    fn answer(&self) -> usize {
        self.answers.iter().sum()
    }
}

/// 1 → "1st", 2 → "2nd", 13 → "13th". For talking about positions in words.
fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// "3 instructions", "1 instruction".
fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// One colour of the barcode as a coloured block.
/// `wide`: 3 screen columns with the colour as background (small barcodes); otherwise 2
/// columns, just a coloured letter. `mark`: one of the two clashing colours, made to stand out.
fn cell(c: u8, wide: bool, mark: bool) -> Span<'static> {
    let ch = c as char;
    let (col, _) = colour(c);
    match (c == b'?', wide, mark) {
        (true, true, _) => Span::from(" ? ").dark_gray(),
        (true, false, _) => Span::from("? ").dark_gray(),
        (false, true, false) => Span::from(format!(" {ch} ")).black().bg(col),
        (false, true, true) => Span::from(format!("[{ch}]")).black().bold().bg(col),
        (false, false, false) => Span::from(format!("{ch} ")).fg(col).bold(),
        (false, false, true) => Span::from(format!("{ch} ")).black().bold().bg(col),
    }
}

/// An instruction in the ⇒ row: its colour, or `·` when any colour would do.
fn instruction_cell(c: Option<u8>, wide: bool) -> Span<'static> {
    match (c, wide) {
        (Some(c), _) => cell(c, wide, false),
        (None, true) => Span::from(" · ").dark_gray(),
        (None, false) => Span::from("· ").dark_gray(),
    }
}

struct Diagram {
    /// Part 1's barcodes, then part 2's one long barcode (all of them joined).
    barcodes: Vec<Vec<u8>>,
    long: Vec<u8>,
    /// True when every try is shown, one per step.
    small: bool,
    runs: [Run; 2],
    phase: Phase,
    /// How many of the current part's tries are done.
    done: usize,
}

impl Diagram {
    fn new(input: &str) -> Self {
        let barcodes: Vec<Vec<u8>> = parse(input).into_iter().map(|b| b.to_vec()).collect();
        let long = barcodes.concat();
        let refs: Vec<&[u8]> = barcodes.iter().map(|b| b.as_slice()).collect();
        let runs = [Run::new(&refs), Run::new(&[&long])];
        Self {
            small: runs[0].shown.len() + runs[1].shown.len() <= SMALL,
            barcodes,
            long,
            runs,
            phase: Phase::Intro,
            done: 0,
        }
    }

    /// The part on screen right now (0 or 1), if any.
    fn part(&self) -> Option<usize> {
        match self.phase {
            Phase::Intro => None,
            Phase::Part1 => Some(0),
            Phase::Part2 | Phase::Done => Some(1),
        }
    }

    /// Tries per step in the current part.
    fn chunk(&self) -> usize {
        match self.part() {
            Some(p) if !self.small => self.runs[p].shown.len().div_ceil(STEPS_PER_PART).max(1),
            _ => 1,
        }
    }

    /// The try to draw: the latest one, or at the end, part 2's winning try.
    fn focus(&self) -> Option<(usize, &Shown)> {
        let part = self.part()?;
        let run = &self.runs[part];
        match self.phase {
            Phase::Done => run.shown.last().map(|s| (part, s)),
            _ if self.done > 0 => Some((part, &run.shown[self.done - 1])),
            _ => None,
        }
    }

    fn barcode(&self, part: usize, i: usize) -> &[u8] {
        if part == 0 {
            &self.barcodes[i]
        } else {
            &self.long
        }
    }

    /// "Barcode 3" in part 1, "The long barcode" in part 2.
    fn barcode_name(&self, part: usize, i: usize) -> String {
        if part == 0 {
            format!("Barcode {}", i + 1)
        } else {
            "The long barcode".to_string()
        }
    }

    // ---------------------------------------------------------------- the barcode in rows

    fn render_rows(&self, f: &mut Frame, area: Rect) {
        let Some((part, s)) = self.focus() else {
            // The intro: no tries yet, so just show the first barcode.
            let first = self.barcodes.first().map_or(&[][..], |b| b.as_slice());
            let mut lines = vec![Line::from(first.iter().map(|&c| cell(c, true, false)).collect::<Vec<_>>())];
            lines.push(Line::from(""));
            lines.push(Line::from("Press → to try lengths one at a time, or space to play.").dark_gray());
            let block = Block::bordered().title(" Barcode 1 ");
            f.render_widget(Paragraph::new(lines).block(block), area);
            return;
        };

        let b = self.barcode(part, s.barcode);
        let (n, p) = (b.len(), s.t.p);
        let inner = area.inner(Margin::new(1, 1));
        let width = inner.width as usize;

        // The row labels on the left: the position (counting from 1) of each row's first colour.
        let label_w = n.max(1).to_string().len().max(2) + 3;
        let label = |text: String| Span::from(format!("{text:>w$} │ ", w = label_w - 3)).dark_gray();

        // Big cells if a whole row fits, else small ones.
        let wide = label_w + p * 3 <= width;
        let cw = if wide { 3 } else { 2 };
        let marked = |i: usize| s.t.clash.is_some_and(|(a, z)| i == a || i == z);

        let mut lines = vec![];

        // 1. The barcode in one line, if it fits.
        if n * cw <= width {
            lines.push(Line::from(b.iter().enumerate().map(|(i, &c)| cell(c, wide, marked(i))).collect::<Vec<_>>()));
        }
        lines.push(Line::from(format!("Written in rows of {p}:")).dark_gray());

        // 2. The rows: as many as fit, scrolled to show the clash.
        let rows = n.div_ceil(p).max(1);
        let fixed = lines.len() + 2; // the ⇒ row and the ✗/✓ row
        let vr = (inner.height as usize).saturating_sub(fixed).clamp(1, rows);
        let vc = ((width.saturating_sub(label_w)) / cw).clamp(1, p);
        let (r0, c0) = match s.t.clash {
            Some((a, z)) => {
                let (ra, rz) = (a / p, z / p);
                let mid = if rz - ra < vr { (ra + rz) / 2 } else { rz };
                let col = z % p;
                (
                    mid.saturating_sub(vr / 2).min(rows - vr),
                    col.saturating_sub(vc / 2).min(p - vc),
                )
            }
            None => (0, 0),
        };
        for r in r0..r0 + vr {
            let mut spans = vec![label((r * p + 1).to_string())];
            for c in c0..c0 + vc {
                let i = r * p + c;
                if i < n {
                    spans.push(cell(b[i], wide, marked(i)));
                }
            }
            lines.push(Line::from(spans));
        }

        // 3. The instruction list, and whether each column is happy.
        let list = instructions(b, p);
        let mut spans = vec![label("⇒".to_string())];
        spans.extend(list[c0..c0 + vc].iter().map(|&c| instruction_cell(c, wide)));
        lines.push(Line::from(spans));

        let mut spans = vec![Span::from(" ".repeat(label_w))];
        for c in c0..c0 + vc {
            let pad = if wide { " " } else { "" };
            spans.push(match s.t.clash {
                Some((_, z)) if z % p == c => Span::from(format!("{pad}✗ ")).red().bold(),
                Some(_) => Span::from(" ".repeat(cw)),
                None => Span::from(format!("{pad}✓ ")).green(),
            });
        }
        lines.push(Line::from(spans));

        let mut title = if part == 0 {
            format!(" Barcode {} of {} · trying {p} ", s.barcode + 1, self.barcodes.len())
        } else {
            format!(" Long barcode · trying {p} ")
        };
        if vr < rows || vc < p {
            title.push_str(&format!(
                "· rows {}–{} of {} · cols {}–{} ",
                r0 + 1,
                r0 + vr,
                rows,
                c0 + 1,
                c0 + vc,
            ));
        }
        f.render_widget(Paragraph::new(lines).block(Block::bordered().title(title)), area);
    }

    // ---------------------------------------------------------------- the two parts

    fn part_lines(&self, part: usize) -> Vec<Line<'static>> {
        let run = &self.runs[part];
        let finished_part = match (part, self.phase) {
            (0, Phase::Part1) | (1, Phase::Part2) => false,
            _ => true,
        };
        let done = if finished_part { run.shown.len() } else { self.done };
        let latest = done.checked_sub(1).map(|i| &run.shown[i]);

        let mut lines = vec![];
        if part == 0 {
            let (finished, total) = latest.map_or((0, 0), |s| (s.finished, s.total));
            lines.push(Line::from("each line is its own barcode").dark_gray());
            lines.push(Line::from(format!("barcodes done {finished} of {}", self.barcodes.len())));
            // On the example, show the sum being built up: 3 + 2 + 5 = 10.
            if self.small && finished > 1 {
                let terms: Vec<String> = run.answers[..finished].iter().map(|a| a.to_string()).collect();
                lines.push(Line::from(format!("instructions {} = {total}", terms.join(" + "))));
            } else {
                lines.push(Line::from(format!("instructions {total}")));
            }
        } else {
            lines.push(Line::from(format!("all lines joined: one barcode {} long", self.long.len())).dark_gray());
            lines.push(Line::from(format!("lengths tried {done}")));
        }
        if finished_part {
            lines.push(Line::from(format!("answer {}", run.answer())).yellow().bold());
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

    /// What the latest try found, in words.
    fn try_words(&self, part: usize, s: &Shown) -> String {
        let b = self.barcode(part, s.barcode);
        let p = s.t.p;
        let name = self.barcode_name(part, s.barcode);
        match s.t.clash {
            Some((a, z)) => format!(
                "{name}, trying {}. In rows of {p}, the {} and {} colours land in the same column \
                 (column {}), so one instruction would have to print both. But one is {} and the \
                 other is {}: {p} is too few.",
                plural(p, "instruction"),
                ordinal(a + 1),
                ordinal(z + 1),
                z % p + 1,
                colour(b[a]).1,
                colour(b[z]).1,
            ),
            None => {
                // Spell out short lists in full; long ones just start, then "…".
                const SHOW: usize = 16;
                let mut list: Vec<String> = instructions(b, p)
                    .iter()
                    .take(SHOW)
                    .map(|c| c.map_or("any".to_string(), |c| (c as char).to_string()))
                    .collect();
                if p > SHOW {
                    list.push("…".to_string());
                }
                format!(
                    "{name}, trying {}. Every column holds just one colour (a ? fits any colour), so \
                     this works. The instructions: {}. {name} needs {p}.",
                    plural(p, "instruction"),
                    list.join(" ")
                )
            }
        }
    }

    fn explanation(&self) -> Vec<Line<'static>> {
        let mut text = match self.phase {
            Phase::Intro => vec![
                Line::from("The idea").bold(),
                Line::from(
                    "The printer repeats its instruction list over and over. With 3 instructions, the \
                     1st, 4th, 7th… colours all come from the 1st instruction, the 2nd, 5th, 8th… from \
                     the 2nd, and so on. So write the barcode in rows of 3: each column comes from one \
                     instruction, and must not hold two different colours. A ? fits anything.",
                ),
                Line::from(
                    "Try 1 instruction, then 2, then 3… and stop at the first length where every column \
                     is fine. In code: first_clash() finds the first column with two colours.",
                ),
            ],
            Phase::Part1 => vec![
                Line::from("Part 1 · each barcode on its own").bold(),
                Line::from("Find the fewest instructions for each barcode, and add them up."),
            ],
            Phase::Part2 => vec![
                Line::from("Part 2 · one long barcode").bold(),
                Line::from(
                    "The newlines were a mistake: it's all one barcode. Same question, same method, \
                     just much longer rows.",
                ),
            ],
            Phase::Done => vec![
                Line::from(format!("Part 1: {}   Part 2: {}", self.runs[0].answer(), self.runs[1].answer()))
                    .yellow()
                    .bold(),
                Line::from(
                    "Shown above: part 2's winning length. Every column of the long barcode holds just \
                     one colour.",
                ),
            ],
        };

        if let (Phase::Part1 | Phase::Part2, Some((part, s))) = (self.phase, self.focus()) {
            text.push(Line::from(""));
            if self.small {
                text.push(Line::from(self.try_words(part, s)).yellow());
            } else if part == 0 {
                text.push(
                    Line::from(format!(
                        "Fast-forwarding about {} tries a step. Latest: barcode {} of {}, {} colours \
                         long, trying {}.",
                        self.chunk(),
                        s.barcode + 1,
                        self.barcodes.len(),
                        self.barcodes[s.barcode].len(),
                        s.t.p,
                    ))
                    .yellow(),
                );
            } else {
                text.push(
                    Line::from(format!(
                        "Fast-forwarding about {} lengths a step. {}",
                        self.chunk(),
                        self.try_words(part, s)
                    ))
                    .yellow(),
                );
            }
        }

        if !self.small {
            text.push(Line::from(""));
            text.push(
                Line::from("Tip: press e for the puzzle's example and watch every single try.").dark_gray(),
            );
        }
        text
    }
}

impl Visual for Diagram {
    fn step(&mut self) -> bool {
        let len = |d: &Self| d.part().map_or(0, |p| d.runs[p].shown.len());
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
        let len = self.part().map_or(0, |p| self.runs[p].shown.len());
        match self.phase {
            Phase::Part1 | Phase::Part2 if self.done < len => {
                Duration::from_millis(if self.small { 2000 } else { 120 })
            }
            _ => Duration::from_millis(3000),
        }
    }

    fn render(&self, f: &mut Frame, area: Rect) {
        use Constraint::{Fill, Length, Percentage};

        // The rows on the left, the two parts on the right, the words underneath. The words get
        // 10 lines (less on a small screen); the rows scroll if they don't fit above.
        let words = 10.min(area.height / 2);
        let [top, explain] = Layout::vertical([Fill(1), Length(words)]).areas(area);
        let [rows, boxes] = Layout::horizontal([Percentage(60), Fill(1)]).areas(top);
        self.render_rows(f, rows);

        let [p1, p2] = Layout::vertical([Length(6), Fill(1)]).areas(boxes);
        self.render_box(f, p1, " Part 1 · each line on its own ", Phase::Part1, 0);
        self.render_box(f, p2, " Part 2 · one long barcode ", Phase::Part2, 1);

        let explain = explain.inner(Margin::new(1, 1));
        f.render_widget(Paragraph::new(self.explanation()).wrap(Wrap { trim: true }), explain);
    }
}
