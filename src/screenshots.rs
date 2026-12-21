//! Screenshots for the README, made from the real TUI.
//!
//!   cargo test screenshots -- --ignored
//!
//! Drives the app the way the keys would (pick a day, open a view, press `e` for the puzzle's
//! example, step forward), draws it into an off-screen terminal, and saves each frame as an
//! SVG in docs/images/. Only the puzzle examples are shown: AoC asks that inputs stay private.

use std::fmt::Write as _;

use ratatui::{
    backend::TestBackend,
    buffer::Buffer,
    style::{Color, Modifier},
    Terminal,
};

use crate::app::App;

const WIDTH: u16 = 110;
const HEIGHT: u16 = 26;

/// One screenshot: which day, which view, and how many steps in.
struct Shot {
    file: &'static str,
    day: usize,
    view: View,
    steps: usize,
}

enum View {
    Menu,
    Diagram,
    Story,
}

const SHOTS: &[Shot] = &[
    Shot { file: "menu", day: 3, view: View::Menu, steps: 0 },
    // Part 1 tries 9 edges; part 2's 8th edge is the tilted diamond.
    Shot { file: "day03-diagram", day: 3, view: View::Diagram, steps: 17 },
    // 5 straight squares × 4 sides, the owl, then halfway round the tilted square.
    Shot { file: "day03-story", day: 3, view: View::Story, steps: 23 },
];

#[test]
#[ignore = "writes docs/images/*.svg; run with --ignored"]
fn screenshots() {
    let dir = format!("{}/docs/images", env!("CARGO_MANIFEST_DIR"));
    std::fs::create_dir_all(&dir).unwrap();

    for shot in SHOTS {
        let mut app = App::new();
        app.selected = shot.day - 1;
        match shot.view {
            View::Menu => {}
            View::Diagram => {
                app.open_visual(); // opens on your input...
                app.toggle_example(); // ...so switch to the example, like pressing `e`
            }
            View::Story => app.open_story(), // the story opens on the example already
        }
        for _ in 0..shot.steps {
            app.step_visual();
        }

        let mut terminal = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).unwrap();
        terminal.draw(|f| crate::draw(f, &app)).unwrap();
        let buffer = terminal.backend().buffer();
        std::fs::write(format!("{dir}/{}.svg", shot.file), to_svg(buffer)).unwrap();
    }
}

// ---------------------------------------------------------------- buffer → SVG

const CELL_W: f32 = 8.4;
const CELL_H: f32 = 18.0;
const BACKGROUND: &str = "#0c0c0c";
const FOREGROUND: &str = "#cccccc";

/// The Windows Terminal "Campbell" colours, so the pictures look like the real thing.
fn hex(color: Color) -> Option<String> {
    let rgb = |r: u8, g: u8, b: u8| Some(format!("#{r:02x}{g:02x}{b:02x}"));
    match color {
        Color::Reset => None,
        Color::Black => rgb(12, 12, 12),
        Color::Red => rgb(197, 15, 31),
        Color::Green => rgb(19, 161, 14),
        Color::Yellow => rgb(193, 156, 0),
        Color::Blue => rgb(0, 55, 218),
        Color::Magenta => rgb(136, 23, 152),
        Color::Cyan => rgb(58, 150, 221),
        Color::Gray => rgb(204, 204, 204),
        Color::DarkGray => rgb(118, 118, 118),
        Color::LightRed => rgb(231, 72, 86),
        Color::LightGreen => rgb(22, 198, 12),
        Color::LightYellow => rgb(249, 241, 165),
        Color::LightBlue => rgb(59, 120, 255),
        Color::LightMagenta => rgb(180, 0, 158),
        Color::LightCyan => rgb(97, 214, 214),
        Color::White => rgb(242, 242, 242),
        Color::Rgb(r, g, b) => rgb(r, g, b),
        Color::Indexed(i) => {
            // The 256-colour palette: 16 basic colours, a 6×6×6 cube, then 24 greys.
            let level = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
            match i {
                0..=15 => hex([
                    Color::Black, Color::Red, Color::Green, Color::Yellow, Color::Blue, Color::Magenta,
                    Color::Cyan, Color::Gray, Color::DarkGray, Color::LightRed, Color::LightGreen,
                    Color::LightYellow, Color::LightBlue, Color::LightMagenta, Color::LightCyan, Color::White,
                ][i as usize]),
                16..=231 => {
                    let n = i - 16;
                    rgb(level(n / 36), level(n / 6 % 6), level(n % 6))
                }
                _ => {
                    let g = 8 + (i - 232) * 10;
                    rgb(g, g, g)
                }
            }
        }
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn to_svg(buffer: &Buffer) -> String {
    let (w, h) = (buffer.area.width, buffer.area.height);
    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" font-family="Cascadia Mono, Consolas, 'DejaVu Sans Mono', monospace" font-size="14">"#,
        w as f32 * CELL_W + 16.0,
        h as f32 * CELL_H + 16.0
    );
    let _ = write!(svg, r#"<rect width="100%" height="100%" rx="6" fill="{BACKGROUND}"/><g transform="translate(8 8)">"#);

    for y in 0..h {
        // Work out each cell's look, then write runs of cells that look the same together.
        let cells: Vec<(String, String, Option<String>, Modifier)> = (0..w)
            .map(|x| {
                let cell = &buffer[(x, y)];
                let mut fg = hex(cell.fg).unwrap_or_else(|| FOREGROUND.into());
                let mut bg = hex(cell.bg);
                if cell.modifier.contains(Modifier::REVERSED) {
                    let old_bg = bg.unwrap_or_else(|| BACKGROUND.into());
                    bg = Some(fg);
                    fg = old_bg;
                }
                (cell.symbol().to_string(), fg, bg, cell.modifier)
            })
            .collect();

        let top = y as f32 * CELL_H;
        let mut x = 0;
        while x < cells.len() {
            let (_, fg, bg, modifier) = &cells[x];
            let mut end = x + 1;
            while end < cells.len() && (&cells[end].1, &cells[end].2, &cells[end].3) == (fg, bg, modifier) {
                end += 1;
            }
            if let Some(bg) = bg {
                let _ = write!(
                    svg,
                    r#"<rect x="{}" y="{top}" width="{}" height="{CELL_H}" fill="{bg}"/>"#,
                    x as f32 * CELL_W,
                    (end - x) as f32 * CELL_W
                );
            }
            // Each character gets its own x, so the columns line up whatever the font.
            let (mut xs, mut text) = (vec![], String::new());
            for (i, cell) in cells[x..end].iter().enumerate() {
                if cell.0.trim().is_empty() {
                    continue;
                }
                xs.push(format!("{:.1}", (x + i) as f32 * CELL_W));
                text.push_str(&cell.0);
            }
            if !text.is_empty() {
                let mut style = String::new();
                if modifier.contains(Modifier::BOLD) {
                    style.push_str(r#" font-weight="bold""#);
                }
                if modifier.contains(Modifier::ITALIC) {
                    style.push_str(r#" font-style="italic""#);
                }
                if modifier.contains(Modifier::CROSSED_OUT) {
                    style.push_str(r#" text-decoration="line-through""#);
                }
                if modifier.contains(Modifier::DIM) {
                    style.push_str(r#" opacity="0.6""#);
                }
                let _ = write!(
                    svg,
                    r#"<text x="{}" y="{}" fill="{fg}"{style} xml:space="preserve">{}</text>"#,
                    xs.join(" "),
                    top + CELL_H * 0.75,
                    escape(&text)
                );
            }
            x = end;
        }
    }
    svg.push_str("</g></svg>\n");
    svg
}
