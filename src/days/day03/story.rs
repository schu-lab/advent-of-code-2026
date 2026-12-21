//! Day 3 story mode: a picture-book version of the puzzle, made for kids.
//!
//! Elsie the Elf and the Elves have come to a foggy forest to collect petrichor, the smell of
//! rain on the ground. The best comes from wild forests, but was this one planted? Planted
//! trees often stand at the corners of perfect squares. Glim the firefly flies around looking
//! for them, clearing the fog as it glows: first straight squares (part 1), then, after a wise
//! owl hoots a tip, tilted ones too (part 2).
//!
//! Scenes: Intro → Straight (one hop per step) → Owl → Tilted → End

use std::collections::HashSet;
use std::time::Duration;

use ratatui::{
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::{checks, is_tree, parse, tree_positions, Pos, Rule};
use crate::app::Visual;

/// Registered as `story` in this day's `DAY` (see mod.rs).
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Story::new(input))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Scene {
    Intro,
    Straight,
    Owl,
    Tilted,
    End,
}

/// Forests with at most this many squares are told slowly: Glim flies each square one side
/// per step.
const SMALL: usize = 12;
/// In a bigger forest, Glim's first few squares are told slowly too. After that it speeds up,
/// finishing a whole square (and soon several) per step, and the words switch to "Zip zip!".
const WARM_UP: usize = 3;
/// Slowest and fastest wait between steps, in milliseconds.
const SLOW_MS: u64 = 2500;
const FAST_MS: u64 = 30;

const GOLD: Color = Color::Yellow;
const SOIL: Color = Color::Rgb(160, 110, 60);
const FOG: Color = Color::Rgb(110, 110, 125);

struct Story {
    grid: Vec<Vec<bool>>,
    rows: usize,
    cols: usize,
    /// Part 1's squares, each as four corners in the order Glim flies them.
    straight: Vec<[Pos; 4]>,
    /// Part 2's extra squares: the tilted ones. Part 2's answer is straight + tilted.
    tilted: Vec<[Pos; 4]>,
    scene: Scene,
    /// How far Glim has got in the current flying scene: sides flown (small forest) or
    /// squares finished (big forest).
    t: usize,
}

impl Story {
    fn new(input: &str) -> Self {
        let grid = parse(input);
        let trees = tree_positions(&grid);
        let straight = checks(&grid, &trees, Rule::Level).filter(|c| c.found).map(|c| c.corners).collect();
        // Part 2 finds the straight squares again; keep only the ones whose first edge slopes.
        let tilted = checks(&grid, &trees, Rule::AnyAngle)
            .filter(|c| c.found && c.corners[0].0 != c.corners[1].0)
            .map(|c| c.corners)
            .collect();
        Self {
            rows: grid.len(),
            cols: grid.first().map_or(0, |l| l.len()),
            grid,
            straight,
            tilted,
            scene: Scene::Intro,
            t: 0,
        }
    }

    fn small(&self) -> bool {
        self.straight.len() + self.tilted.len() <= SMALL
    }

    /// The squares of the scene Glim is flying (or last flew).
    fn squares(&self) -> &[[Pos; 4]] {
        if self.scene >= Scene::Tilted {
            &self.tilted
        } else {
            &self.straight
        }
    }

    /// Steps the current flying scene takes: 4 sides per square, or 1 square per step.
    fn scene_len(&self) -> usize {
        if self.small() {
            4 * self.squares().len()
        } else {
            self.squares().len()
        }
    }

    /// True once Glim is going too fast to tell each square in words.
    fn zooming(&self) -> bool {
        !self.small() && self.t > WARM_UP
    }

    /// Where Glim is in the current scene: (squares finished, the square it's on and how
    /// many of its 4 sides it has flown).
    fn progress(&self) -> (usize, Option<(usize, usize)>) {
        match self.scene {
            Scene::Intro => (0, None),
            Scene::Owl | Scene::End => (self.squares().len(), None),
            _ if self.t == 0 => (0, None),
            _ if self.small() => {
                let (square, sides) = ((self.t - 1) / 4, (self.t - 1) % 4 + 1);
                (square + (sides == 4) as usize, Some((square, sides)))
            }
            _ => (self.t, Some((self.t - 1, 4))),
        }
    }

    /// Straight and tilted squares found so far.
    fn found(&self) -> (usize, usize) {
        let (done, _) = self.progress();
        match self.scene {
            Scene::Intro => (0, 0),
            Scene::Straight => (done, 0),
            Scene::Owl => (self.straight.len(), 0),
            _ => (self.straight.len(), done),
        }
    }

    /// Every finished square so far, in both scenes.
    fn finished_squares(&self) -> Vec<[Pos; 4]> {
        let (s, t) = self.found();
        self.straight[..s].iter().chain(&self.tilted[..t]).copied().collect()
    }

    /// The square Glim is flying right now, and how many sides of it are done.
    fn flying(&self) -> Option<([Pos; 4], usize)> {
        let (_, current) = self.progress();
        current.map(|(i, sides)| (self.squares()[i], sides))
    }

    /// What the storybook says on this page.
    fn narration(&self) -> String {
        let (s, t) = (self.straight.len(), self.tilted.len());
        match self.scene {
            Scene::Intro => "The train stops in a big, misty forest. The Elves are here to collect petrichor: \
                             the lovely smell of rain on the ground! The best petrichor comes from WILD forests. \
                             But did someone plant this one? People who plant trees often put them at the \
                             corners of perfect squares. Elsie's friend Glim the firefly will go and look!"
                .to_string(),
            Scene::Straight | Scene::Tilted if self.zooming() => {
                let (done, _) = self.progress();
                format!(
                    "There are SO many trees! Glim zooms around the forest, glowing brighter and brighter. \
                     {done} of {} squares found.",
                    self.squares().len()
                )
            }
            Scene::Straight | Scene::Tilted => {
                let Some((square, sides)) = self.flying() else { return String::new() };
                let (done, _) = self.progress();
                let tilted = self.scene == Scene::Tilted;
                let [a, b, ..] = square;
                let (down, right) = (b.0 - a.0, b.1 - a.1);
                match sides {
                    1 if tilted => format!(
                        "Glim lands on a tree and flies on a slant: {right} steps across and {down} down. \
                         Another tree!"
                    ),
                    1 => format!("Glim lands on a tree and flies {right} steps straight across. Another tree!"),
                    2 => "Now Glim makes a perfect corner turn and flies the very same distance again. \
                          A third tree!"
                        .to_string(),
                    3 => "Turn, and the same distance again... a fourth tree!".to_string(),
                    _ => format!(
                        "One more turn and Glim is back where it started. Four trees, four equal sides, four \
                         perfect corners: that's {} square number {}!",
                        if tilted { "tilted" } else { "straight" },
                        done
                    ),
                }
            }
            Scene::Owl => format!(
                "Glim found {s} straight squares. Then a wise old owl hoots from a branch: \"Squares can \
                 lean over too, you know!\" A square tipped on its side still has four equal sides and \
                 four perfect corners. Off Glim goes again, looking for tilted ones."
            ),
            Scene::End => format!(
                "Glim found {s} straight squares and {t} tilted ones: {} squares in all! So many squares... \
                 somebody DID plant this forest. The Elves pack up their jars and go looking for a wild one. \
                 You earned two gold stars!",
                s + t
            ),
        }
    }

    /// Who is talking, and what they say.
    fn speech(&self) -> (&'static str, &'static str) {
        match self.scene {
            Scene::Intro => ("Elsie", "Is this forest wild, or did someone plant it?"),
            Scene::Straight | Scene::Tilted if self.zooming() => ("Glim", "Zip zip zip zip!"),
            Scene::Straight | Scene::Tilted => match self.flying() {
                Some((_, 4)) => ("Glim", "Bzz-bzz! A square!"),
                _ if self.scene == Scene::Tilted => ("Glim", "Wheee, sideways!"),
                _ => ("Glim", "Bzz... tree!"),
            },
            Scene::Owl => ("Owl", "Hoo! Try tipping your squares!"),
            Scene::End => ("Glim", "Glow-tastic!"),
        }
    }

    fn elf(&self) -> Vec<Line<'static>> {
        let face = if self.scene == Scene::End { "  (^o^)  " } else { "  (^_^)  " };
        vec![
            Line::from("    *").fg(GOLD),
            Line::from("   /^\\").green(),
            Line::from(face),
            Line::from(vec![Span::from("  /|").red(), Span::from("=").green(), Span::from("|\\").red()]),
            Line::from("   / \\").green(),
        ]
    }

    fn info(&self) -> Vec<Line<'static>> {
        let (who, said) = self.speech();
        let (s, t) = self.found();
        let mut lines = vec![
            Line::from(vec![Span::from(format!("{who}: ")).bold(), Span::from(format!("“{said}”")).italic()]),
            Line::from(""),
            Line::from(format!("Straight squares: {s}")).fg(GOLD).bold(),
        ];
        if self.scene >= Scene::Owl {
            lines.push(Line::from(format!("Tilted squares: {t}")).fg(GOLD).bold());
        }
        if self.scene >= Scene::Owl {
            let mut stars = vec![Span::from(format!("⭐ Secret code 1: {}", self.straight.len())).fg(GOLD)];
            if self.scene == Scene::End {
                let all = self.straight.len() + self.tilted.len();
                stars.push(Span::from(format!("   ⭐ Secret code 2: {all}")).fg(GOLD).bold());
            }
            lines.push(Line::from(stars));
        }
        lines
    }

    /// The forest: trees, drifting fog, the squares Glim has found, and Glim itself.
    fn render_forest(&self, f: &mut Frame, area: Rect) {
        // Small forests are blown up so each tree has room around it.
        let (cw, ch) = if self.rows <= 12 && self.cols <= 20 { (4, 2) } else { (2, 1) };
        let vr = (area.height as usize / ch).clamp(1, self.rows.max(1));
        let vc = (area.width as usize / cw).clamp(1, self.cols.max(1));

        // Follow Glim around a big forest.
        let flying = self.flying();
        let (mid_r, mid_c) = flying.map_or((0, 0), |(sq, _)| {
            (sq.iter().map(|p| p.0).sum::<i64>() / 4, sq.iter().map(|p| p.1).sum::<i64>() / 4)
        });
        let r0 = (mid_r - vr as i64 / 2).clamp(0, self.rows.saturating_sub(vr) as i64);
        let c0 = (mid_c - vc as i64 / 2).clamp(0, self.cols.saturating_sub(vc) as i64);

        // Trees Glim has visited glow, and the fog clears around them.
        let finished = self.finished_squares();
        let mut glowing: HashSet<Pos> = finished.iter().flatten().copied().collect();
        if let Some((sq, sides)) = flying {
            glowing.extend(&sq[..=sides.min(3)]);
        }
        let clear = |(r, c): Pos| (-1..=1).any(|dr| (-1..=1).any(|dc| glowing.contains(&(r + dr, c + dc))));

        // Paint into a buffer of (character, style), one per screen cell.
        let (w, h) = (vc * cw, vr * ch);
        let mut buf = vec![vec![(' ', Style::new()); w]; h];
        for (y, row) in buf.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                let pos = (r0 + (y / ch) as i64, c0 + (x / cw) as i64);
                let on_spot = y % ch == 0 && x % cw == 0;
                *cell = if on_spot && is_tree(&self.grid, pos) {
                    if glowing.contains(&pos) {
                        ('♣', Style::new().fg(GOLD).bold())
                    } else if clear(pos) {
                        ('♣', Style::new().light_green())
                    } else {
                        ('♣', Style::new().fg(Color::Rgb(40, 110, 50)))
                    }
                } else if clear(pos) {
                    if on_spot { ('.', Style::new().fg(SOIL)) } else { (' ', Style::new()) }
                } else {
                    // Fog: a fixed patchy pattern, so it stays still.
                    match (x * 7919 + y * 104_729) % 17 {
                        0..=4 => ('░', Style::new().fg(FOG)),
                        5..=6 => ('▒', Style::new().fg(FOG)),
                        _ => (' ', Style::new()),
                    }
                };
            }
        }

        // Glim's paths: finished squares in soft green (small forests only, or it gets busy),
        // and the sides of the square it's flying now in gold.
        let mut paths: Vec<([Pos; 4], usize, Style)> = vec![];
        if self.small() {
            paths.extend(finished.iter().map(|&sq| (sq, 4, Style::new().green())));
        }
        if let Some((sq, sides)) = flying {
            paths.push((sq, sides, Style::new().fg(GOLD).bold()));
        }
        for (sq, sides, style) in paths {
            for i in 0..sides {
                let (a, b) = (sq[i], sq[(i + 1) % 4]);
                let (ay, ax) = ((a.0 - r0) as f64 * ch as f64, (a.1 - c0) as f64 * cw as f64);
                let (by, bx) = ((b.0 - r0) as f64 * ch as f64, (b.1 - c0) as f64 * cw as f64);
                let n = (by - ay).abs().max((bx - ax).abs()) as usize;
                for k in 1..n {
                    let t = k as f64 / n as f64;
                    let (y, x) = ((ay + (by - ay) * t).round(), (ax + (bx - ax) * t).round());
                    if y >= 0.0 && x >= 0.0 && (y as usize) < h && (x as usize) < w {
                        let cell = &mut buf[y as usize][x as usize];
                        if cell.0 != '♣' {
                            *cell = ('·', style);
                        }
                    }
                }
            }
        }

        // Glim itself, on the tree it just reached.
        if let Some((sq, sides)) = flying {
            let (r, c) = sq[sides % 4];
            let (y, x) = ((r - r0) * ch as i64, (c - c0) * cw as i64);
            if y >= 0 && x >= 0 && (y as usize) < h && (x as usize) < w {
                let glow = '✶';
                buf[y as usize][x as usize] = (glow, Style::new().black().on_yellow().bold());
            }
        }

        let lines: Vec<Line> = buf
            .into_iter()
            .map(|row| Line::from(row.into_iter().map(|(c, s)| Span::styled(c.to_string(), s)).collect::<Vec<_>>()))
            .collect();

        // Centre the forest in the space it has.
        let [mid] = Layout::horizontal([Constraint::Length(w as u16)]).flex(Flex::Center).areas(area);
        f.render_widget(Paragraph::new(lines), mid);
    }

    /// What each picture on the forest map means. Uses the same symbols and colours as
    /// `render_forest`, so if you change one there, change it here too.
    fn legend(&self) -> Vec<Line<'static>> {
        let key = |symbol: &'static str, style: Style, words: &'static str| {
            Line::from(vec![Span::styled(symbol, style), Span::from(format!("  {words}"))])
        };
        let mut lines = vec![
            key("✶", Style::new().black().on_yellow().bold(), "Glim the firefly"),
            key("♣", Style::new().fg(GOLD).bold(), "tree Glim visited"),
            key("♣", Style::new().light_green(), "tree, fog cleared"),
            key("♣", Style::new().fg(Color::Rgb(40, 110, 50)), "tree in the fog"),
            key("·", Style::new().fg(GOLD).bold(), "Glim's path now"),
        ];
        if self.small() {
            lines.push(key("·", Style::new().green(), "a square found"));
        }
        lines.push(key(".", Style::new().fg(SOIL), "ground"));
        lines.push(key("░", Style::new().fg(FOG), "fog"));
        lines
    }
}

impl Visual for Story {
    fn step(&mut self) -> bool {
        let n = self.scene_len();
        match self.scene {
            Scene::Intro => {
                self.scene = Scene::Straight;
                self.t = 1.min(n);
            }
            Scene::Straight | Scene::Tilted if self.t < n => {
                // Once zooming, Glim finishes more and more squares per step.
                let batch = if self.zooming() { (n / 150).max(1) } else { 1 };
                self.t = (self.t + batch).min(n);
            }
            Scene::Straight => self.scene = Scene::Owl,
            Scene::Owl => {
                self.scene = Scene::Tilted;
                self.t = 1.min(self.scene_len());
            }
            Scene::Tilted => self.scene = Scene::End,
            Scene::End => {}
        }
        self.scene != Scene::End
    }

    fn interval(&self) -> Duration {
        match self.scene {
            Scene::Straight | Scene::Tilted if self.t < self.scene_len() => {
                // Slow while each step is being told in words, then speeding up:
                // 400ms, 200ms, 133ms, 100ms… down to FAST_MS.
                let ms = if self.zooming() {
                    (400 / (self.t - WARM_UP) as u64).max(FAST_MS)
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
        let [header, book, elf_row, forest] = Layout::vertical([Length(1), Length(5), Length(6), Fill(1)]).areas(area);

        // The title.
        let title = Line::from("🌲 Day 3 · Foggy Forest 🌲").green().bold();
        f.render_widget(Paragraph::new(title).alignment(Alignment::Center), header);

        // The storybook page.
        let page = Paragraph::new(self.narration())
            .wrap(Wrap { trim: true })
            .block(Block::bordered().border_style(Style::new().green()));
        f.render_widget(page, book);

        // Elsie, and what's being said.
        let [elf, info] = Layout::horizontal([Length(16), Fill(1)]).areas(elf_row);
        f.render_widget(Paragraph::new(self.elf()), elf);
        f.render_widget(Paragraph::new(self.info()), info);

        // The forest, with the key to its pictures on the right.
        let [forest, key] = Layout::horizontal([Fill(1), Length(26)]).areas(forest);
        self.render_forest(f, forest);
        let key_box = Block::bordered().title(" Key ").border_style(Style::new().dark_gray());
        f.render_widget(Paragraph::new(self.legend()).block(key_box), key);
    }
}
