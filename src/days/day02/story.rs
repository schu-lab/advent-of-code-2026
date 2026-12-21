//! Day 2 story mode: a picture-book version of the puzzle, made for kids.
//!
//! Elsie the Elf meets Sprout, a little farm robot that rolls along rows of rainbow flags,
//! watering the plants as it goes. Its instruction card says which colour flag to go to next.
//! First Sprout follows the card in order (part 1). That isn't far enough, so Elsie snips the
//! card into pieces and sorts them into colour buckets (the tally), and Sprout always picks
//! the piece that sends it farthest (part 2).
//!
//! Scenes: Intro → Walk1 (one flag per step) → TooShort → Buckets → Walk2 → End

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::{distance, parse, rearrange, tally, COLOURS};
use crate::app::Visual;

/// Registered as `story` in this day's `DAY` (see mod.rs).
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Story::new(input))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Scene {
    Intro,
    Walk1,
    TooShort,
    Buckets,
    Walk2,
    End,
}

/// Cards with at most this many colours are told slowly, one hop per page.
const SMALL: usize = 30;
/// On a longer card, Sprout's first few hops are told slowly too. After that it speeds up
/// (still one hop per step, just quicker) and the words switch to "ZOOOOOM!".
const WARM_UP: usize = 6;
/// Slowest and fastest wait between hops, in milliseconds.
const SLOW_MS: u64 = 2500;
const FAST_MS: u64 = 25;

const NAMES: [&str; 6] = ["RED", "ORANGE", "YELLOW", "GREEN", "BLUE", "VIOLET"];
const GOLD: Color = Color::Yellow;
const SOIL: Color = Color::Rgb(160, 110, 60);

/// Terminal colour for each flag colour. Colour 208 is orange in the 256-colour palette.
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

fn letter_span(c: u64) -> Span<'static> {
    Span::styled(letter(c).to_string(), Style::new().fg(colour(c)).bold())
}

/// One trip across the field: the card Sprout follows, and how far along the field it is
/// after each colour. `positions[0]` is 0, the red flag where Sprout starts.
struct Walk {
    card: Vec<u64>,
    positions: Vec<u64>,
}

impl Walk {
    fn new(card: Vec<u64>) -> Self {
        let mut positions = vec![0];
        let mut here = 0;
        for &target in &card {
            let last = positions[positions.len() - 1];
            positions.push(last + distance(here, target));
            here = target;
        }
        Self { card, positions }
    }

    fn total(&self) -> u64 {
        self.positions[self.positions.len() - 1]
    }

    /// How far the `k`th colour on the card (counting from 1) sent Sprout.
    fn hop(&self, k: usize) -> u64 {
        self.positions[k] - self.positions[k - 1]
    }
}

struct Story {
    walk1: Walk,
    walk2: Walk,
    /// How many pieces of each colour went into the buckets.
    counts: [u64; 6],
    scene: Scene,
    /// How many colours Sprout has followed on the current walk. Each step adds one.
    done: usize,
}

impl Story {
    fn new(input: &str) -> Self {
        let card = parse(input);
        Self {
            counts: tally(&card),
            walk2: Walk::new(rearrange(&card)),
            walk1: Walk::new(card),
            scene: Scene::Intro,
            done: 0,
        }
    }

    fn len(&self) -> usize {
        self.walk1.card.len()
    }

    /// True once Sprout is going too fast to tell each hop in words.
    fn zooming(&self) -> bool {
        self.len() > SMALL && self.done > WARM_UP
    }

    /// The walk in the picture right now, and how many colours of it Sprout has done.
    fn walk(&self) -> (&Walk, usize) {
        let n = self.len();
        match self.scene {
            Scene::Intro => (&self.walk1, 0),
            Scene::Walk1 => (&self.walk1, self.done),
            Scene::TooShort => (&self.walk1, n),
            Scene::Buckets => (&self.walk2, 0),
            Scene::Walk2 => (&self.walk2, self.done),
            Scene::End => (&self.walk2, n),
        }
    }

    /// The last hop: (colour Sprout came from, colour it went to, how far). None before the first.
    fn last_hop(&self) -> Option<(u64, u64, u64)> {
        let (walk, k) = self.walk();
        if k == 0 || !matches!(self.scene, Scene::Walk1 | Scene::Walk2) {
            return None;
        }
        Some((walk.positions[k - 1] % 6, walk.positions[k] % 6, walk.hop(k)))
    }

    /// Pieces left in each bucket after Sprout has used `k` of them.
    fn buckets_after(&self, k: usize) -> [u64; 6] {
        let mut left = self.counts;
        for &c in &self.walk2.card[..k] {
            left[c as usize] -= 1;
        }
        left
    }

    /// Buckets Sprout looked in and found empty before picking its `k`th piece.
    fn empty_buckets_checked(&self, k: usize) -> Vec<u64> {
        let here = self.walk2.positions[k - 1] % 6;
        let target = self.walk2.positions[k] % 6;
        let left = self.buckets_after(k - 1);
        (0..6)
            .map(|back| (here + 6 - back) % 6)
            .take_while(|&c| c != target)
            .filter(|&c| left[c as usize] == 0)
            .collect()
    }

    /// What the storybook says on this page.
    fn narration(&self) -> String {
        let n = self.len();
        let (a1, a2) = (self.walk1.total(), self.walk2.total());
        match self.scene {
            Scene::Intro => format!(
                "The train stops at a big farm. RUMBLE... BOOM! This farm catches thunder from storms! \
                 Elsie meets Sprout, a little robot that waters the plants. Sprout rolls along rows of \
                 flags: red, orange, yellow, green, blue, violet, again and again, all across the field. \
                 Its card has {n} colours on it."
            ),
            Scene::Walk1 if !self.zooming() => {
                let (from, to, hop) = self.last_hop().unwrap_or((0, 0, 0));
                let how = if from == to {
                    format!(
                        "It's already standing on a {} flag, but it needs the NEXT one, so it goes all the \
                         way round the rainbow: {hop} flags!",
                        NAMES[to as usize]
                    )
                } else {
                    format!("That's {hop} flags away!")
                };
                format!(
                    "Sprout reads {} on its card and rolls to the very next {} flag. {how} Splish, splash, \
                     it waters every plant on the way.",
                    letter(to),
                    NAMES[to as usize]
                )
            }
            Scene::Walk1 => format!(
                "Sprout's card is very long, so it speeds up and zooms from flag to flag! \
                 {} of {n} colours done.",
                self.done
            ),
            Scene::TooShort => format!(
                "Sprout went {a1} flags. \"Not far enough!\" sigh the Elves. The rest of the field is \
                 still thirsty. The broken keyboard can't type a new card, but they CAN cut this card up \
                 and put the colours in a new order!"
            ),
            Scene::Buckets => "Snip, snip! Elsie cuts the card into little pieces and sorts them into \
                               colour buckets. Sprout drives back to the start. Now it can pick any piece it likes!"
                .to_string(),
            Scene::Walk2 if !self.zooming() => {
                let (_, to, hop) = self.last_hop().unwrap_or((0, 0, 0));
                let empty = self.empty_buckets_checked(self.done);
                let skipped = if empty.is_empty() {
                    String::new()
                } else {
                    let names: Vec<&str> = empty.iter().map(|&c| NAMES[c as usize]).collect();
                    format!("The {} bucket is empty, so ", names.join(" and "))
                };
                format!(
                    "Sprout's trick: pick the piece that sends it FARTHEST. Its own colour is best (a whole \
                     rainbow!), then the colour just behind it, and so on. {skipped}Sprout picks {}: {hop} flags!",
                    NAMES[to as usize]
                )
            }
            Scene::Walk2 => format!(
                "Sprout's trick: always pick the piece that sends it FARTHEST. Now it's zooming! \
                 {} of {n} pieces used.",
                self.done
            ),
            Scene::End => format!(
                "The same pieces in a new order, and Sprout went {a2} flags instead of {a1}! The whole \
                 field is watered and the plants are growing. You earned two gold stars!"
            ),
        }
    }

    /// Who is talking, and what they say.
    fn speech(&self) -> (&'static str, String) {
        match self.scene {
            Scene::Intro => ("Sprout", "BEEP BOOP! I am Sprout. I follow the flags!".into()),
            Scene::Walk1 | Scene::Walk2 if self.zooming() => ("Sprout", "ZOOOOOM!".into()),
            Scene::Walk1 => match self.last_hop() {
                Some((from, to, _)) if from == to => ("Sprout", "Round the whole rainbow I go!".into()),
                Some((_, to, _)) => ("Sprout", format!("{} flag! Beep!", NAMES[to as usize])),
                None => ("Sprout", "Beep?".into()),
            },
            Scene::TooShort => ("Sprout", "Bzzt... my battery is fine. My card is too short!".into()),
            Scene::Buckets => ("Elsie", "Into the buckets you go!".into()),
            Scene::Walk2 => ("Sprout", "The FARTHEST one, please!".into()),
            Scene::End => ("Sprout", "BEEP BEEP HOORAY!".into()),
        }
    }

    fn elf(&self) -> Vec<Line<'static>> {
        let face = if self.scene == Scene::End { "  (^o^)  " } else { "  (^_^)  " };
        let mut arms = vec![Span::from("  /|").red(), Span::from("=").green(), Span::from("|\\").red()];
        if self.scene == Scene::Buckets {
            arms.push(Span::from(" ✂").white()); // snip snip
        }
        vec![
            Line::from("    *").fg(GOLD),
            Line::from("   /^\\").green(),
            Line::from(face),
            Line::from(arms),
            Line::from("   / \\").green(),
        ]
    }

    /// The card as coloured letters: done ones grey, the latest highlighted, at most `max`.
    fn card_line(card: &[u64], done: usize, max: usize) -> Vec<Span<'static>> {
        let from = done.saturating_sub(1).min(card.len().saturating_sub(max));
        let mut spans = vec![];
        if from > 0 {
            spans.push(Span::from(format!("+{from} more… ")).dark_gray());
        }
        for (i, &c) in card.iter().enumerate().skip(from).take(max) {
            let mut s = letter_span(c);
            if i + 1 == done {
                s = s.reversed();
            } else if i < done {
                s = s.dark_gray().crossed_out();
            }
            spans.push(s);
            spans.push(Span::from(" "));
        }
        if card.len() > from + max {
            spans.push(Span::from(format!(" +{} more", card.len() - from - max)).dark_gray());
        }
        spans
    }

    fn info(&self) -> Vec<Line<'static>> {
        let (who, said) = self.speech();
        let mut lines = vec![
            Line::from(vec![Span::from(format!("{who}: ")).bold(), Span::from(format!("“{said}”")).italic()]),
            Line::from(""),
        ];
        let (walk, k) = self.walk();

        if self.scene <= Scene::TooShort {
            let mut card = vec![Span::from("Card: ")];
            card.extend(Self::card_line(&walk.card, k, 20));
            lines.push(Line::from(card));
        } else {
            // (The buckets themselves are drawn below, by `buckets()`.)
            let mut card = vec![Span::from("New card: ")];
            card.extend(Self::card_line(&walk.card[..k], k, 20));
            lines.push(Line::from(card));
        }

        lines.push(Line::from(format!("Flags travelled: {}", walk.positions[k])).fg(GOLD).bold());
        if self.scene >= Scene::TooShort {
            let mut stars = vec![Span::from(format!("⭐ Secret code 1: {}", self.walk1.total())).fg(GOLD)];
            if self.scene == Scene::End {
                stars.push(Span::from(format!("   ⭐ Secret code 2: {}", self.walk2.total())).fg(GOLD).bold());
            }
            lines.push(Line::from(stars));
        }
        lines
    }

    /// Six buckets of card pieces, drawn as pictures that empty out as Sprout uses them:
    ///
    ///      ×3
    ///   \▒▒▒▒▒▒▒/
    ///    \▒▒▒▒▒/
    ///     \▒▒▒/
    ///    ✓ BLUE      <- the piece Sprout just took (✗ = looked in, but it was empty)
    fn buckets(&self) -> Vec<Line<'static>> {
        /// Columns per bucket, including the gap to the next one.
        const W: usize = 12;
        let (_, k) = self.walk();
        let left = self.buckets_after(k);
        let (took, checked) = match self.last_hop() {
            Some((_, to, _)) if self.scene == Scene::Walk2 => (Some(to), self.empty_buckets_checked(k)),
            _ => (None, vec![]),
        };

        // Each row of the picture is built across all six buckets, left to right.
        let mut rows: Vec<Vec<Span>> = vec![vec![]; 5];
        for c in 0..6u64 {
            let (now, full) = (left[c as usize], self.counts[c as usize]);
            // How many of the 3 layers still have pieces in them: full bucket = 3, empty = 0.
            let level = if full == 0 { 0 } else { (3 * now).div_ceil(full) };
            let style = if now == 0 { Style::new().dark_gray() } else { Style::new().fg(colour(c)) };
            let layer = |n: u64, inside: usize| {
                let fill = if level >= n { "▒" } else { " " };
                fill.repeat(inside)
            };

            rows[0].push(Span::styled(format!("{:^W$}", format!("×{now}")), style.bold()));
            // Top layer is widest; each one down is 2 narrower and indented by 1.
            for (row, (n, inside)) in [(3, 7), (2, 5), (1, 3)].into_iter().enumerate() {
                let pad = " ".repeat(row + 1);
                let edge = Style::new().fg(SOIL);
                rows[row + 1].push(Span::styled(format!("{pad}\\"), edge));
                rows[row + 1].push(Span::styled(layer(n, inside), style));
                rows[row + 1].push(Span::styled(format!("/{pad}"), edge));
                rows[row + 1].push(Span::from(" ".repeat(W - inside - 2 * (row + 1) - 2)));
            }

            let (mark, name_style) = if Some(c) == took {
                ("✓ ", Style::new().fg(colour(c)).bold().reversed())
            } else if checked.contains(&c) {
                ("✗ ", Style::new().dark_gray().crossed_out())
            } else {
                ("", style)
            };
            rows[4].push(Span::styled(format!("{:^W$}", format!("{mark}{}", NAMES[c as usize])), name_style));
        }
        rows.into_iter().map(Line::from).collect()
    }

    /// The field: a hop arc, the flags, Sprout, and the plants it has watered.
    fn render_field(&self, f: &mut Frame, area: Rect) {
        let (walk, k) = self.walk();
        let pos = walk.positions[k] as usize;
        let prev = if k > 0 && self.last_hop().is_some() { walk.positions[k - 1] as usize } else { pos };

        // Each flag takes two columns, after a 2-column margin so Sprout fits on the first flag.
        // Pick a window of the endless field that shows the hop.
        let cells = (area.width as usize / 2).saturating_sub(1).max(16);
        let mut start = prev.saturating_sub(cells / 3);
        if pos + 4 >= start + cells {
            start = pos + 5 - cells;
        }
        let window = start..start + cells;
        let col = |p: usize| 2 + (p - start) * 2; // screen column of flag p

        // The hop: an arc from where Sprout was to where it is now, with the distance on top.
        let mut label = String::new();
        let mut arc = String::new();
        if pos > prev {
            let middle = (col(prev) + col(pos)) / 2;
            label = format!("{:middle$}hop {}!", "", walk.hop(k));
            arc = window
                .clone()
                .map(|p| match p {
                    _ if p == prev => "╭─",
                    _ if p == pos => "╮ ",
                    _ if p > prev && p < pos => "──",
                    _ => "  ",
                })
                .collect();
            arc.insert_str(0, "  "); // the left margin
        }

        // The flags: a coloured block with its letter, like a little banner.
        let margin = || Span::from("  ");
        let flags: Vec<Span> = std::iter::once(margin())
            .chain(window.clone().flat_map(|p| {
                let c = (p % 6) as u64;
                let s = Span::styled(letter(c).to_string(), Style::new().black().bg(colour(c)).bold());
                [s, Span::from(" ")]
            }))
            .collect();

        // Sprout, standing under its flag. It looks dizzy after a full lap.
        let eyes = match (self.scene, self.last_hop()) {
            (Scene::End, _) => "[^_^]",
            (Scene::TooShort, _) => "[-_-]",
            (_, Some((from, to, _))) if from == to => "[@_@]",
            _ => "[o_o]",
        };
        let wheels = if k % 2 == 0 { " o-o " } else { " O-O " };
        let x = col(pos) as i32 - 2;
        let robot = [
            place(vec![Span::from(eyes).cyan().bold()], x),
            place(vec![Span::from("/|=|\\").cyan()], x),
            place(vec![Span::from(wheels).dark_gray()], x),
        ];

        // The soil: plants Sprout has watered on this walk, and dry ground ahead.
        let soil: Vec<Span> = std::iter::once(margin())
            .chain(window.clone().map(|p| {
                if p >= 1 && p <= pos {
                    let s = Span::from("♣ ").green();
                    if p > prev {
                        s.bold() // watered on this hop
                    } else {
                        s
                    }
                } else {
                    Span::from(". ").fg(SOIL)
                }
            }))
            .collect();

        let mut lines = vec![Line::from(label).fg(GOLD).bold(), Line::from(arc).fg(GOLD), Line::from(flags)];
        lines.extend(robot);
        lines.push(Line::from(soil));
        lines.push(Line::from(format!("  Plants watered: {pos}")).green());

        let [_, field] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(lines.len() as u16)]).areas(area);
        f.render_widget(Paragraph::new(lines), field);
    }
}

/// Put a row of ASCII art at column `x`. A negative `x` means it's partly off the left
/// edge, so that many characters are cut from the front.
fn place(spans: Vec<Span<'static>>, x: i32) -> Line<'static> {
    if x >= 0 {
        let mut placed = vec![Span::from(" ".repeat(x as usize))];
        placed.extend(spans);
        return Line::from(placed);
    }
    let mut skip = (-x) as usize;
    let mut placed = Vec::new();
    for span in spans {
        let len = span.content.len();
        if skip >= len {
            skip -= len;
        } else {
            placed.push(Span::styled(span.content[skip..].to_string(), span.style));
            skip = 0;
        }
    }
    Line::from(placed)
}

/// A strip of falling rain, with the odd flash of lightning. Changes a few times a second.
fn storm(width: usize, x0: usize) -> Line<'static> {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() / 300) as usize;
    let spans: Vec<Span> = (0..width)
        .map(|x| match ((x + x0) * 7919 + t * 104_729) % 41 {
            0 => Span::from("ϟ").fg(GOLD).bold(),
            3 | 17 => Span::from("'").light_blue(),
            9 | 29 => Span::from(",").light_blue(),
            _ => Span::from(" "),
        })
        .collect();
    Line::from(spans)
}

impl Visual for Story {
    fn step(&mut self) -> bool {
        let n = self.len();
        match self.scene {
            Scene::Intro => {
                self.scene = Scene::Walk1;
                self.done = 1.min(n);
            }
            Scene::Walk1 | Scene::Walk2 if self.done < n => self.done += 1,
            Scene::Walk1 => self.scene = Scene::TooShort,
            Scene::TooShort => {
                self.scene = Scene::Buckets;
                self.done = 0;
            }
            Scene::Buckets => {
                self.scene = Scene::Walk2;
                self.done = 1.min(n);
            }
            Scene::Walk2 => self.scene = Scene::End,
            Scene::End => {}
        }
        self.scene != Scene::End
    }

    fn interval(&self) -> Duration {
        match self.scene {
            Scene::Walk1 | Scene::Walk2 if self.done < self.len() => {
                // Slow while each hop is being told in words, then speeding up hop by hop:
                // 400ms, 200ms, 133ms, 100ms… down to FAST_MS.
                let ms = if self.zooming() {
                    (400 / (self.done - WARM_UP) as u64).max(FAST_MS)
                } else {
                    SLOW_MS
                };
                Duration::from_millis(ms)
            }
            // Leave time to read each page.
            _ => Duration::from_millis(4500),
        }
    }

    fn render(&self, f: &mut Frame, area: Rect) {
        use Constraint::{Fill, Length};
        // The buckets only appear once Elsie has cut up the card.
        let buckets = if self.scene >= Scene::Buckets { self.buckets() } else { vec![] };
        let [header, book, elf_row, bucket_row, field] = Layout::vertical([
            Length(1),
            Length(5),
            Length(6),
            Length(buckets.len() as u16),
            Fill(1),
        ])
        .areas(area);

        // Title with a thunderstorm on both sides.
        let title = "  🌈 Day 2 · Fulminating Farmland 🌈  ";
        let side = (header.width as usize).saturating_sub(title.chars().count() + 4) / 2;
        let mut spans = storm(side, 0).spans;
        spans.push(Span::from(title).green().bold());
        spans.extend(storm(side, 500).spans);
        f.render_widget(Paragraph::new(Line::from(spans)).alignment(Alignment::Center), header);

        // The storybook page.
        let page = Paragraph::new(self.narration())
            .wrap(Wrap { trim: true })
            .block(Block::bordered().border_style(Style::new().green()));
        f.render_widget(page, book);

        // Elsie, and what's being said.
        let [elf, info] = Layout::horizontal([Length(16), Fill(1)]).areas(elf_row);
        f.render_widget(Paragraph::new(self.elf()), elf);
        f.render_widget(Paragraph::new(self.info()), info);

        // Buckets line up under the speech text, to the right of Elsie.
        let [_, bucket_area] = Layout::horizontal([Length(16), Fill(1)]).areas(bucket_row);
        f.render_widget(Paragraph::new(buckets), bucket_area);

        self.render_field(f, field);
    }
}
