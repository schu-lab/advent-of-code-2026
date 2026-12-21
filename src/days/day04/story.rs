//! Day 4 story mode: a picture-book version of the puzzle, made for kids.
//!
//! Elsie the Elf reaches a port full of shipping containers whose barcodes the storm has
//! smudged. The printer is broken, but Pip the parrot can paint: teach it a few colours and it
//! says them over and over, painting a stripe for each. Every colour Pip learns costs one
//! cracker, so Elsie tries 1 colour, then 2, then 3… until Pip paints the box right (part 1).
//! Then the Elves realise the list was one giant barcode all along (part 2).
//!
//! Under each box's barcode we draw what Pip painted. Pip stops at the first wrong stripe, so
//! you can see exactly where a too-short song goes wrong.
//!
//! Scenes: Intro → Boxes (one song per step) → Oops → Giant → End

use std::time::Duration;

use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use super::{colour, instructions, parse, tries, Try};
use crate::app::Visual;

/// Registered as `story` in this day's `DAY` (see mod.rs).
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Story::new(input))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Scene {
    Intro,
    Boxes,
    Oops,
    Giant,
    End,
}

/// Inputs with at most this many songs in total are told slowly, one song per step.
const SMALL: usize = 60;
/// On a bigger input, the first few songs are told slowly too. After that Pip speeds up,
/// singing more and more songs per step, and the words switch to "Paint-paint-paint!".
const WARM_UP: usize = 3;
/// Slowest and fastest wait between steps, in milliseconds.
const SLOW_MS: u64 = 2500;
const FAST_MS: u64 = 30;

const GOLD: Color = Color::Yellow;

/// One song Pip tried: which box (`None` = the giant barcode), and how it went.
#[derive(Clone, Copy)]
struct Song {
    on_box: Option<usize>,
    t: Try,
}

struct Story {
    boxes: Vec<Vec<u8>>,
    giant: Vec<u8>,
    /// Part 1's songs (box after box), then part 2's songs (all on the giant barcode).
    box_songs: Vec<Song>,
    giant_songs: Vec<Song>,
    scene: Scene,
    /// How many songs of the current scene Pip has sung.
    t: usize,
}

impl Story {
    fn new(input: &str) -> Self {
        let boxes: Vec<Vec<u8>> = parse(input).into_iter().map(|b| b.to_vec()).collect();
        let giant = boxes.concat();
        let box_songs = boxes
            .iter()
            .enumerate()
            .flat_map(|(i, b)| tries(b).into_iter().map(move |t| Song { on_box: Some(i), t }))
            .collect();
        let giant_songs = tries(&giant).into_iter().map(|t| Song { on_box: None, t }).collect();
        Self { boxes, giant, box_songs, giant_songs, scene: Scene::Intro, t: 0 }
    }

    fn small(&self) -> bool {
        self.box_songs.len() + self.giant_songs.len() <= SMALL
    }

    /// The songs of the scene Pip is singing (or last sang).
    fn songs(&self) -> &[Song] {
        if self.scene >= Scene::Giant {
            &self.giant_songs
        } else {
            &self.box_songs
        }
    }

    /// True once Pip is going too fast to tell each song in words.
    fn zooming(&self) -> bool {
        !self.small() && self.t > WARM_UP
    }

    /// The song on screen: the latest one in a singing scene, or the one that finished the
    /// giant barcode at the end.
    fn song(&self) -> Option<Song> {
        match self.scene {
            Scene::Boxes | Scene::Giant if self.t > 0 => Some(self.songs()[self.t - 1]),
            Scene::End => self.giant_songs.last().copied(),
            _ => None,
        }
    }

    /// The barcode a song is painted on.
    fn barcode(&self, on_box: Option<usize>) -> &[u8] {
        match on_box {
            Some(i) => &self.boxes[i],
            None => &self.giant,
        }
    }

    /// The barcode in the picture right now (with no song yet in the intro and on the Oops page).
    fn pictured(&self) -> &[u8] {
        match (self.scene, self.song()) {
            (_, Some(s)) => self.barcode(s.on_box),
            (Scene::Intro, None) | (Scene::Boxes, None) => self.boxes.first().map_or(&[][..], |b| b.as_slice()),
            _ => &self.giant,
        }
    }

    /// Pip's song as colours. A colour that only ever lands on smudges could be anything; Pip
    /// picks red.
    fn tune(&self, s: Song) -> Vec<u8> {
        instructions(self.barcode(s.on_box), s.t.p).into_iter().map(|c| c.unwrap_or(b'r')).collect()
    }

    /// Boxes painted so far, and the crackers they cost.
    fn boxes_done(&self) -> (usize, usize) {
        let sung = match self.scene {
            Scene::Intro => 0,
            Scene::Boxes => self.t,
            _ => self.box_songs.len(),
        };
        let good = self.box_songs[..sung].iter().filter(|s| s.t.clash.is_none());
        (good.clone().count(), good.map(|s| s.t.p).sum())
    }

    fn box_answer(&self) -> usize {
        self.box_songs.iter().filter(|s| s.t.clash.is_none()).map(|s| s.t.p).sum()
    }

    fn giant_answer(&self) -> usize {
        self.giant_songs.last().map_or(0, |s| s.t.p)
    }

    /// What Elsie teaches, in words: "2 colours: red and green". Songs longer than 4 colours
    /// are just counted ("a song of 29 colours"); the picture of Pip's song shows them.
    fn tune_words(&self, s: Song) -> String {
        let tune = self.tune(s);
        let names: Vec<&str> = tune.iter().map(|&c| colour(c).1).collect();
        match names.as_slice() {
            [one] => format!("1 colour: {one}"),
            [rest @ .., last] if names.len() <= 4 => format!("{} colours: {} and {last}", names.len(), rest.join(", ")),
            _ => format!("a song of {} colours", names.len()),
        }
    }

    /// What the storybook says on this page.
    fn narration(&self) -> String {
        match self.scene {
            Scene::Intro => "The train stops at a busy port full of shipping containers. A storm has smudged \
                             their barcodes, and the printer is broken... but Pip the parrot can paint! Teach \
                             Pip some colours and it sings them over and over, painting a stripe for each. \
                             Every colour Pip learns costs a cracker, so Elsie teaches as few as she can. \
                             Smudged stripes can be any colour."
                .to_string(),
            Scene::Boxes | Scene::Giant if self.zooming() => {
                if self.scene == Scene::Boxes {
                    let (done, crackers) = self.boxes_done();
                    format!(
                        "So many boxes! Pip paints faster and faster. {done} of {} boxes painted, {crackers} \
                         crackers so far.",
                        self.boxes.len()
                    )
                } else {
                    let p = self.song().map_or(0, |s| s.t.p);
                    format!(
                        "Elsie keeps teaching Pip longer and longer songs. {p} colours now, and still a \
                         stripe goes wrong somewhere..."
                    )
                }
            }
            Scene::Boxes | Scene::Giant => {
                let Some(s) = self.song() else { return String::new() };
                let what = match s.on_box {
                    Some(i) => format!("Box {}", i + 1),
                    None => "The giant barcode".to_string(),
                };
                let (p, tune) = (s.t.p, self.tune_words(s));
                match s.t.clash {
                    Some((_, z)) => {
                        let b = self.barcode(s.on_box);
                        let sang = self.tune(s)[z % p];
                        let too_few = if p == 1 { "1 colour isn't".to_string() } else { format!("{p} colours aren't") };
                        format!(
                            "{what}: Elsie teaches Pip {tune}. Pip sings and paints, over and over... but \
                             stripe {} should be {}, and Pip sings {}! Squawk! {too_few} enough.",
                            z + 1,
                            colour(b[z]).1,
                            colour(sang).1,
                        )
                    }
                    None => format!(
                        "{what}: Elsie teaches Pip {tune}. Pip sings and paints, and every single stripe \
                         comes out right! That's {} for this one.",
                        if p == 1 { "1 cracker".to_string() } else { format!("{p} crackers") }
                    ),
                }
            }
            Scene::Oops => format!(
                "All {} boxes are done, for {} crackers! But then the Elves come running. Oops! That list \
                 wasn't lots of little barcodes at all. It was ONE giant barcode, {} stripes long, \
                 chopped into lines by mistake. It goes all the way around the biggest container!",
                self.boxes.len(),
                self.box_answer(),
                self.giant.len()
            ),
            Scene::End => format!(
                "Pip learns a song of {} colours and paints the whole giant barcode perfectly. The Elves \
                 scan it, and there are the parabolas! Pip needed {} crackers for the little boxes and \
                 {} for the giant one. You earned two gold stars!",
                self.giant_answer(),
                self.box_answer(),
                self.giant_answer()
            ),
        }
    }

    /// Who is talking, and what they say.
    fn speech(&self) -> (&'static str, &'static str) {
        match self.scene {
            Scene::Intro => ("Elsie", "Pip, can you paint these barcodes for us?"),
            Scene::Boxes | Scene::Giant if self.zooming() => ("Pip", "Paint-paint-paint-squawk!"),
            Scene::Boxes | Scene::Giant => match self.song() {
                Some(s) if s.t.clash.is_some() => ("Pip", "Squawk! Wrong colour!"),
                _ => ("Pip", "Squawk! Cracker, please!"),
            },
            Scene::Oops => ("Elsie", "Wait... it's all ONE barcode?!"),
            Scene::End => ("Pip", "Crackers for everyone!"),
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

    fn parrot(&self) -> Vec<Line<'static>> {
        let eye = if matches!(self.song(), Some(s) if s.t.clash.is_some()) { "x" } else { "o" };
        vec![
            Line::from(""),
            Line::from("   __").green(),
            Line::from(vec![Span::from(format!("  ({eye} ")).green(), Span::from(">").fg(GOLD).bold()]),
            Line::from("  /)_)").red(),
            Line::from("   \"\"").fg(GOLD),
        ]
    }

    fn info(&self) -> Vec<Line<'static>> {
        let (who, said) = self.speech();
        let mut lines = vec![
            Line::from(vec![Span::from(format!("{who}: ")).bold(), Span::from(format!("“{said}”")).italic()]),
            Line::from(""),
        ];
        if let Some(s) = self.song() {
            let mut spans = vec![Span::from("Pip's song: ")];
            for &c in self.tune(s).iter().take(30) {
                spans.push(Span::from("█").fg(colour(c).0));
            }
            if s.t.p > 30 {
                spans.push(Span::from(format!("… ({} colours)", s.t.p)));
            }
            lines.push(Line::from(spans));
        }
        let (_, crackers) = self.boxes_done();
        lines.push(Line::from(format!("Crackers for the boxes: {crackers}")).fg(GOLD).bold());
        if self.scene >= Scene::Oops {
            let mut stars = vec![Span::from(format!("⭐ Secret code 1: {}", self.box_answer())).fg(GOLD)];
            if self.scene == Scene::End {
                stars.push(Span::from(format!("   ⭐ Secret code 2: {}", self.giant_answer())).fg(GOLD).bold());
            }
            lines.push(Line::from(stars));
        }
        lines
    }

    /// The container's barcode, with Pip's paint underneath. Long barcodes wrap onto more
    /// lines, and scroll to where Pip went wrong.
    fn render_paint(&self, f: &mut Frame, area: Rect) {
        let b = self.pictured();
        let song = self.song();
        let n = b.len();
        // Pip paints up to and including the first wrong stripe (or everything, if it's right).
        let tune = song.map(|s| self.tune(s));
        let painted = match song {
            None => 0,
            Some(s) => s.t.clash.map_or(n, |(_, z)| z + 1),
        };
        let wrong = song.and_then(|s| s.t.clash).map(|(_, z)| z);

        // Each stripe is 2 screen columns. Each line of stripes takes 3 rows on screen: the
        // box, Pip's paint, and a row for the ▲ marker.
        let per_line = (area.width as usize / 2).max(1);
        let total_lines = n.div_ceil(per_line).max(1);
        let visible = (area.height as usize / 3).clamp(1, total_lines);
        let focus_line = wrong.unwrap_or(painted.saturating_sub(1)) / per_line;
        let first = focus_line.saturating_sub(visible / 2).min(total_lines - visible);

        let mut lines = vec![];
        for l in first..first + visible {
            let range = l * per_line..((l + 1) * per_line).min(n);
            let (mut top, mut paint, mut mark) = (vec![], vec![], vec![]);
            for i in range {
                top.push(match b[i] {
                    b'?' => Span::from("░░").dark_gray(),
                    c => Span::from("██").fg(colour(c).0),
                });
                paint.push(match &tune {
                    Some(t) if i < painted => Span::from("██").fg(colour(t[i % t.len()]).0),
                    _ => Span::from("  "),
                });
                mark.push(if Some(i) == wrong { Span::from("▲ ").red().bold() } else { Span::from("  ") });
            }
            lines.push(Line::from(top));
            lines.push(Line::from(paint));
            lines.push(Line::from(mark));
        }
        f.render_widget(Paragraph::new(lines), area);
    }

    /// What each picture means. Uses the same symbols and colours as `render_paint`, so if you
    /// change one there, change it here too.
    fn legend(&self) -> Vec<Line<'static>> {
        let pair = |a: u8, b: u8| {
            let (ca, na) = colour(a);
            let (cb, nb) = colour(b);
            Line::from(vec![
                Span::from("██").fg(ca),
                Span::from(format!(" {na:<7}")),
                Span::from("██").fg(cb),
                Span::from(format!(" {nb}")),
            ])
        };
        vec![
            Line::from("top: the box's barcode"),
            Line::from("under it: Pip's paint"),
            Line::from(vec![Span::from("░░").dark_gray(), Span::from(" smudged: any colour")]),
            Line::from(vec![Span::from("▲ ").red().bold(), Span::from(" wrong colour!")]),
            pair(b'r', b'o'),
            pair(b'y', b'g'),
            pair(b'b', b'v'),
        ]
    }
}

impl Visual for Story {
    fn step(&mut self) -> bool {
        let n = self.songs().len();
        match self.scene {
            Scene::Intro => {
                self.scene = Scene::Boxes;
                self.t = 1.min(n);
            }
            Scene::Boxes | Scene::Giant if self.t < n => {
                // Once zooming, Pip sings more and more songs per step.
                let batch = if self.zooming() { (n / 150).max(1) } else { 1 };
                self.t = (self.t + batch).min(n);
            }
            Scene::Boxes => self.scene = Scene::Oops,
            Scene::Oops => {
                self.scene = Scene::Giant;
                self.t = 1.min(self.songs().len());
            }
            Scene::Giant => self.scene = Scene::End,
            Scene::End => {}
        }
        self.scene != Scene::End
    }

    fn interval(&self) -> Duration {
        match self.scene {
            Scene::Boxes | Scene::Giant if self.t < self.songs().len() => {
                // Slow while each song is being told in words, then speeding up:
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
        let [header, book, people, picture] =
            Layout::vertical([Length(1), Length(6), Length(6), Fill(1)]).areas(area);

        // The title.
        let title = Line::from("📦 Day 4 · Perilous Pier 📦").fg(GOLD).bold();
        f.render_widget(Paragraph::new(title).alignment(Alignment::Center), header);

        // The storybook page.
        let page = Paragraph::new(self.narration())
            .wrap(Wrap { trim: true })
            .block(Block::bordered().border_style(Style::new().fg(GOLD)));
        f.render_widget(page, book);

        // Elsie, Pip, and what's being said.
        let [elf, parrot, info] = Layout::horizontal([Length(12), Length(10), Fill(1)]).areas(people);
        f.render_widget(Paragraph::new(self.elf()), elf);
        f.render_widget(Paragraph::new(self.parrot()), parrot);
        f.render_widget(Paragraph::new(self.info()), info);

        // The barcode and Pip's paint, with the key on the right.
        let [paint, key] = Layout::horizontal([Fill(1), Length(26)]).areas(picture);
        let title = match self.song().map(|s| s.on_box) {
            Some(Some(i)) => format!(" Box {} of {} ", i + 1, self.boxes.len()),
            Some(None) => " The giant barcode ".to_string(),
            None if self.scene >= Scene::Oops => " The giant barcode ".to_string(),
            None => " Box 1 ".to_string(),
        };
        let paint_box = Block::bordered().title(title).border_style(Style::new().dark_gray());
        let inner = paint_box.inner(paint);
        f.render_widget(paint_box, paint);
        self.render_paint(f, inner);
        let key_box = Block::bordered().title(" Key ").border_style(Style::new().dark_gray());
        f.render_widget(Paragraph::new(self.legend()).block(key_box), key);
    }
}
