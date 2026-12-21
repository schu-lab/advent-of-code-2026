//! Day 1 story mode: a picture-book version of the puzzle, made for kids.
//!
//! Elsie the Elf sorts the crates from the dusty shed into piles (that's the tally),
//! lines the piles up from tallest to shortest (the ranking), and loads the three
//! tallest and three shortest piles onto the Christmas train (parts 1 and 2).
//!
//! Scenes: Intro → Sorting (one crate per step) → LineUp → Biggest → Smallest → End

use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::{counts_by_frequency, parse, part1, part2};
use crate::app::Visual;

/// Registered as `story` in this day's `DAY` (see mod.rs).
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Story::new(input))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Scene {
    Intro,
    Sorting,
    LineUp,
    Biggest,
    Smallest,
    End,
}

/// Inputs with at most this many crates are sorted one crate per step.
const SMALL: usize = 30;
/// Bigger inputs are sorted in about this many cartloads.
const CARTLOADS: usize = 25;
/// Most piles drawn on the shed floor at once.
const MAX_PILES: usize = 10;
/// Tallest a pile is drawn.
const MAX_HEIGHT: usize = 8;

const BIG_NAMES: [&str; 3] = ["gizmos", "contraptions", "apparatuses"];
const SMALL_NAMES: [&str; 3] = ["thingamabobs", "thingamajigs", "screws"];

const WOOD: Color = Color::Rgb(205, 133, 63);
const GOLD: Color = Color::Yellow;
const ICE: Color = Color::Cyan;

struct Pile {
    id: u64,
    count: usize,
    style: Style,
}

struct Story {
    ids: Vec<u64>,
    ranked: Vec<(u64, usize)>,
    answer1: u64,
    answer2: u64,
    scene: Scene,
    /// How many crates Elsie has put on piles so far.
    sorted: usize,
    /// Crates per step: 1 for the example, a whole cartload for a big input.
    batch: usize,
    /// When the train started driving away.
    departed: Option<Instant>,
}

impl Story {
    fn new(input: &str) -> Self {
        let ids = parse(input);
        let batch = if ids.len() <= SMALL { 1 } else { ids.len().div_ceil(CARTLOADS) };
        Self {
            ranked: counts_by_frequency(&ids),
            answer1: part1(input),
            answer2: part2(input),
            ids,
            scene: Scene::Intro,
            sorted: 0,
            batch,
            departed: None,
        }
    }

    fn one_at_a_time(&self) -> bool {
        self.batch == 1
    }

    /// The crate Elsie just placed (only while sorting).
    fn current(&self) -> Option<u64> {
        if self.scene != Scene::Sorting {
            return None;
        }
        self.sorted.checked_sub(1).map(|i| self.ids[i])
    }

    /// Piles built from the crates sorted so far, in the order Elsie started them.
    fn piles_so_far(&self) -> Vec<(u64, usize)> {
        let mut piles: Vec<(u64, usize)> = Vec::new();
        let mut index: HashMap<u64, usize> = HashMap::new();
        for &id in &self.ids[..self.sorted] {
            let i = *index.entry(id).or_insert_with(|| {
                piles.push((id, 0));
                piles.len() - 1
            });
            piles[i].1 += 1;
        }
        piles
    }

    /// The three tallest (or shortest) piles' IDs.
    fn top3(&self) -> Vec<u64> {
        self.ranked.iter().take(3).map(|r| r.0).collect()
    }
    fn bottom3(&self) -> Vec<u64> {
        self.ranked.iter().rev().take(3).map(|r| r.0).collect()
    }

    fn named(ids: &[u64], names: &[&str]) -> String {
        let parts: Vec<String> = ids.iter().zip(names).map(|(id, name)| format!("{id} = {name}")).collect();
        parts.join(", ")
    }

    fn code(ids: &[u64], answer: u64) -> String {
        let parts: Vec<String> = ids.iter().map(u64::to_string).collect();
        format!("{} = {answer}", parts.join(" × "))
    }

    /// What the storybook says on this page.
    fn narration(&self) -> String {
        let n = self.ids.len();
        match self.scene {
            Scene::Intro => format!(
                "Too stormy for planes! The Elves found an old Christmas train in a dusty shed. \
                 There are {n} crates with numbers on them, but nobody remembers what the numbers mean!"
            ),
            Scene::Sorting if self.one_at_a_time() => {
                let id = self.current().unwrap_or_default();
                let count = self.ids[..self.sorted].iter().filter(|&&x| x == id).count();
                if count == 1 {
                    format!("Elsie picks up crate {id}. It's the first {id}, so she starts a brand-new pile!")
                } else {
                    format!("Elsie picks up crate {id} and puts it on the {id} pile. Now that pile has {count} crates!")
                }
            }
            Scene::Sorting => format!(
                "So many crates! Elsie uses a cart to move {} at a time, making a pile for each number. \
                 {} of {n} sorted. (Only the tallest piles fit in the picture.)",
                self.batch, self.sorted
            ),
            Scene::LineUp => format!(
                "All {n} crates are sorted into {} piles! Elsie lines them up from TALLEST to SHORTEST, \
                 so it's easy to see which numbers there are lots of.",
                self.ranked.len()
            ),
            Scene::Biggest => format!(
                "An Elf remembers they used to have LOTS of gizmos, contraptions and apparatuses. \
                 So they must be the three tallest piles: {}. Into the train they go!",
                Self::named(&self.top3(), &BIG_NAMES)
            ),
            Scene::Smallest => format!(
                "Grandpa Elf grumbled that thingamabobs, thingamajigs and screws were always rare, \
                 so they're the three shortest piles: {}. All aboard!",
                Self::named(&self.bottom3(), &SMALL_NAMES)
            ),
            Scene::End => "The train is loaded and ready to go. Choo choo! You helped save Christmas \
                           and earned two gold stars!"
                .to_string(),
        }
    }

    /// What Elsie says in her speech bubble.
    fn speech(&self) -> String {
        match self.scene {
            Scene::Intro => "Hi, I'm Elsie! Can you help me sort these crates?".into(),
            Scene::Sorting if self.one_at_a_time() => {
                let id = self.current().unwrap_or_default();
                format!("Crate {id} goes on the {id} pile!")
            }
            Scene::Sorting => "Wheee! A whole cartload at once!".into(),
            Scene::LineUp => "Tallest piles first, please!".into(),
            Scene::Biggest => "The three TALLEST piles!".into(),
            Scene::Smallest => "And the three tiniest piles!".into(),
            Scene::End => "We did it! Bye-bye, train!".into(),
        }
    }

    fn elf(&self) -> Vec<Line<'static>> {
        let face = if self.scene == Scene::End { "  (^o^)  " } else { "  (^_^)  " };
        let mut arms = vec![Span::from("  /|").red(), Span::from("=").green(), Span::from("|\\").red()];
        if let (Some(id), true) = (self.current(), self.one_at_a_time()) {
            arms.push(Span::from(format!(" [{id}]")).fg(GOLD).bold()); // carrying a crate
        }
        vec![
            Line::from("    *").fg(GOLD),
            Line::from("   /^\\").green(),
            Line::from(face),
            Line::from(arms),
            Line::from("   / \\").green(),
        ]
    }

    fn info(&self) -> Vec<Line<'static>> {
        let mut lines = vec![Line::from(format!("“{}”", self.speech())).italic(), Line::from("")];
        if self.scene <= Scene::Sorting {
            // The crates still waiting in the shed.
            let waiting = &self.ids[self.sorted..];
            let mut spans = vec![Span::from("Waiting: ")];
            for id in waiting.iter().take(12) {
                spans.push(Span::from(format!("[{id}]")).fg(WOOD));
            }
            if waiting.len() > 12 {
                spans.push(Span::from(format!(" +{} more", waiting.len() - 12)).dark_gray());
            }
            if waiting.is_empty() {
                spans.push(Span::from("none, all sorted!").green());
            }
            lines.push(Line::from(spans));
            lines.push(Line::from(format!("Sorted: {} of {}", self.sorted, self.ids.len())).dark_gray());
        } else {
            if self.scene >= Scene::Biggest {
                lines.push(
                    Line::from(format!("⭐ Secret code 1:  {}", Self::code(&self.top3(), self.answer1)))
                        .fg(GOLD)
                        .bold(),
                );
            }
            if self.scene >= Scene::Smallest {
                lines.push(
                    Line::from(format!("⭐ Secret code 2:  {}", Self::code(&self.bottom3(), self.answer2)))
                        .fg(ICE)
                        .bold(),
                );
            }
        }
        lines
    }

    /// Which piles to draw on the floor. `None` is a gap ("…") between the tallest and shortest.
    fn piles(&self) -> Vec<Option<Pile>> {
        let plain = Style::new().fg(WOOD);
        if self.scene <= Scene::Sorting {
            let mut piles = self.piles_so_far();
            if piles.len() > MAX_PILES {
                piles.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                piles.truncate(MAX_PILES);
            }
            let current = self.current().filter(|_| self.one_at_a_time());
            piles
                .into_iter()
                .map(|(id, count)| {
                    let style = if Some(id) == current { Style::new().fg(GOLD).bold() } else { plain };
                    Some(Pile { id, count, style })
                })
                .collect()
        } else {
            let n = self.ranked.len();
            let pile = |i: usize| {
                let (id, count) = self.ranked[i];
                let style = if self.scene >= Scene::Biggest && i < 3 {
                    Style::new().fg(GOLD).bold()
                } else if self.scene >= Scene::Smallest && i + 3 >= n {
                    Style::new().fg(ICE).bold()
                } else {
                    plain
                };
                Some(Pile { id, count, style })
            };
            if n <= MAX_PILES {
                (0..n).map(pile).collect()
            } else {
                (0..MAX_PILES - 4).map(&pile).chain([None]).chain((n - 3..n).map(&pile)).collect()
            }
        }
    }

    fn render_floor(&self, f: &mut Frame, area: Rect) {
        let piles = self.piles();
        if piles.is_empty() {
            let text = Paragraph::new("(The shed floor is empty... for now!)")
                .dark_gray()
                .alignment(Alignment::Center);
            f.render_widget(text, Rect { y: area.y + area.height / 2, height: 1, ..area });
            return;
        }

        let id_width = piles.iter().flatten().map(|p| p.id.to_string().len()).max().unwrap_or(2);
        let col = id_width + 3; // "[57]" plus a space
        let height = piles.iter().flatten().map(|p| p.count).max().unwrap_or(1).min(MAX_HEIGHT);

        // Stack crates bottom-up: row 0 is the top of the tallest pile.
        let mut lines: Vec<Line> = (0..height)
            .map(|row| {
                let level = height - row;
                let spans: Vec<Span> = piles
                    .iter()
                    .map(|p| match p {
                        Some(p) if p.count.min(MAX_HEIGHT) >= level => {
                            Span::styled(format!("[{:^w$}] ", p.id, w = id_width), p.style)
                        }
                        None if level == 1 => Span::from(format!("{:^col$}", "…")).dark_gray(),
                        _ => Span::from(" ".repeat(col)),
                    })
                    .collect();
                Line::from(spans)
            })
            .collect();
        lines.push(Line::from("─".repeat(col * piles.len())).dark_gray());
        lines.push(Line::from(
            piles
                .iter()
                .map(|p| match p {
                    Some(p) => Span::styled(format!("{:^col$}", format!("×{}", p.count)), p.style),
                    None => Span::from(" ".repeat(col)),
                })
                .collect::<Vec<_>>(),
        ));

        // Sit the piles on the bottom of the area.
        let [_, floor] = Layout::vertical([Constraint::Fill(1), Constraint::Length(lines.len() as u16)]).areas(area);
        f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), floor);
    }

    fn render_train(&self, f: &mut Frame, area: Rect) {
        // Six cars: the three tallest piles, then the three shortest, once they're loaded.
        let top = self.top3();
        let bottom = self.bottom3();
        let cars: Vec<(String, Style)> = (0..6)
            .map(|i| {
                let loaded = if i < 3 {
                    top.get(i).filter(|_| self.scene >= Scene::Biggest).map(|id| (id, GOLD))
                } else {
                    bottom.get(i - 3).filter(|_| self.scene >= Scene::Smallest).map(|id| (id, ICE))
                };
                match loaded {
                    Some((id, color)) => (format!("{id:^5}"), Style::new().fg(color).bold()),
                    None => ("     ".to_string(), Style::new()),
                }
            })
            .collect();

        // The engine at the front, facing left because that's the way the train drives,
        // then the cars trailing behind it, each coupled (=) to the one in front.
        let mut top_row = vec![Span::from(" _||_____ ").red()];
        let mut mid_row = vec![Span::from("<|  CHOO |").red()];
        let mut wheels = vec![Span::from(" '-o--o-o'").red()];
        for (label, style) in cars {
            top_row.push(Span::from("  _____ ").green());
            mid_row.push(Span::from("=|").green());
            mid_row.push(Span::styled(label, style));
            mid_row.push(Span::from("|").green());
            wheels.push(Span::from(" 'o---o'").dark_gray());
        }
        let train_width = top_row.iter().map(|s| s.content.len()).sum::<usize>() as i32;

        // Parked at the right side of the shed. At the end it drives off to the left,
        // then comes back in from the right and goes around again.
        let width = area.width as i32;
        let parked = (width - train_width - 2).max(0);
        let x = match self.departed {
            None => parked,
            Some(t) => {
                let moved = (t.elapsed().as_millis() / 120) as i32;
                let first_trip = parked + train_width; // distance until it's fully off the left edge
                if moved <= first_trip {
                    parked - moved
                } else {
                    let lap = width + train_width;
                    width - (moved - first_trip) % lap
                }
            }
        };

        let lines: Vec<Line> = [top_row, mid_row, wheels].into_iter().map(|row| place(row, x)).collect();
        f.render_widget(Paragraph::new(lines), area);
    }
}

/// Put a row of ASCII art at column `x`. A negative `x` means it's partly off the left
/// edge, so that many characters are cut from the front. (Off the right edge is cut
/// automatically by the Paragraph.)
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

/// A strip of twinkling snowflakes. Changes a few times a second.
fn snow(width: usize, x0: usize) -> String {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() / 400) as usize;
    (0..width)
        .map(|x| match ((x + x0) * 7919 + t * 104_729) % 37 {
            0 => '*',
            5 => '·',
            11 => '+',
            _ => ' ',
        })
        .collect()
}

impl Visual for Story {
    fn step(&mut self) -> bool {
        let n = self.ids.len();
        match self.scene {
            Scene::Intro => {
                self.scene = Scene::Sorting;
                self.sorted = self.batch.min(n);
            }
            Scene::Sorting if self.sorted < n => self.sorted = (self.sorted + self.batch).min(n),
            Scene::Sorting => self.scene = Scene::LineUp,
            Scene::LineUp => self.scene = Scene::Biggest,
            Scene::Biggest => self.scene = Scene::Smallest,
            Scene::Smallest => {
                self.scene = Scene::End;
                self.departed = Some(Instant::now());
            }
            Scene::End => {}
        }
        self.scene != Scene::End
    }

    fn interval(&self) -> Duration {
        match self.scene {
            Scene::Sorting if self.sorted < self.ids.len() => {
                Duration::from_millis(if self.one_at_a_time() { 900 } else { 300 })
            }
            // Leave time to read each page.
            _ => Duration::from_millis(4000),
        }
    }

    fn render(&self, f: &mut Frame, area: Rect) {
        use Constraint::{Fill, Length};
        let [header, book, elf_row, floor, train] =
            Layout::vertical([Length(1), Length(4), Length(5), Fill(1), Length(3)]).areas(area);

        // Title with snow on both sides.
        let title = "  🎄 Day 1 · The Dusty Shed 🎄  ";
        let side = (header.width as usize).saturating_sub(title.chars().count() + 2) / 2;
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::from(snow(side, 0)).white(),
                Span::from(title).red().bold(),
                Span::from(snow(side, 500)).white(),
            ]))
            .alignment(Alignment::Center),
            header,
        );

        // The storybook page.
        let page = Paragraph::new(self.narration())
            .wrap(Wrap { trim: true })
            .block(Block::bordered().border_style(Style::new().green()));
        f.render_widget(page, book);

        // Elsie and what she's saying.
        let [elf, info] = Layout::horizontal([Length(16), Fill(1)]).areas(elf_row);
        f.render_widget(Paragraph::new(self.elf()), elf);
        f.render_widget(Paragraph::new(self.info()), info);

        self.render_floor(f, floor);
        self.render_train(f, train);
    }
}
