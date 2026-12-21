//! TUI shell. Written once; you shouldn't need to touch this per day.
//!
//!   cargo run        -> TUI day picker
//!   cargo run -- 1   -> print day 1's answers without the TUI (handy with println! debugging)

mod app;
mod days;
#[cfg(test)]
mod screenshots;

use std::io;

use app::{App, PartResult, Screen};
use days::DAYS;
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, List, ListItem, ListState, Paragraph},
    DefaultTerminal, Frame,
};

fn main() -> io::Result<()> {
    if let Some(arg) = std::env::args().nth(1) {
        run_headless(&arg);
        return Ok(());
    }
    let terminal = ratatui::init();
    let result = run(terminal);
    ratatui::restore();
    result
}

fn run_headless(arg: &str) {
    let Some(day) = arg
        .parse::<u8>()
        .ok()
        .and_then(|n| DAYS.iter().find(|d| d.number == n))
    else {
        eprintln!("No solution registered for day {arg}");
        return;
    };
    match app::solve(day) {
        Ok(r) => {
            println!("Part 1: {}  ({:.2?})", r.part1.answer, r.part1.elapsed);
            println!("Part 2: {}  ({:.2?})", r.part2.answer, r.part2.elapsed);
        }
        Err(e) => eprintln!("{e}"),
    }
}

fn run(mut terminal: DefaultTerminal) -> io::Result<()> {
    let mut app = App::new();
    while !app.quit {
        terminal.draw(|f| draw(f, &app))?;
        if event::poll(app.poll_timeout())? {
            // Windows reports both press and release; only act on press.
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(&mut app, key.code);
                }
            }
        }
        app.tick();
    }
    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode) {
    if matches!(app.screen, Screen::Menu) {
        match code {
            KeyCode::Char('q') | KeyCode::Esc => app.quit = true,
            KeyCode::Down | KeyCode::Char('j') => app.next(),
            KeyCode::Up | KeyCode::Char('k') => app.prev(),
            KeyCode::Enter => app.run_selected(),
            KeyCode::Char('v') => app.open_visual(),
            KeyCode::Char('s') => app.open_story(),
            _ => {}
        }
    } else {
        match code {
            KeyCode::Char('q') | KeyCode::Esc => app.screen = Screen::Menu,
            KeyCode::Char(' ') => app.toggle_play(),
            KeyCode::Right | KeyCode::Char('n') => app.step_visual(),
            KeyCode::Left | KeyCode::Char('b') => app.step_back(),
            KeyCode::Char('e') => app.toggle_example(),
            KeyCode::Char('r') => app.restart(),
            _ => {}
        }
    }
}

fn draw(f: &mut Frame, app: &App) {
    let [main, help] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(f.area());

    let help_text = match &app.screen {
        Screen::Menu => {
            draw_menu(f, app, main);
            " ↑/↓ select · Enter run · v diagram · s story · q quit"
        }
        Screen::Visual(v) => {
            let status = if v.finished {
                "done"
            } else if v.playing {
                "playing"
            } else {
                "paused"
            };
            let source = if v.example { "puzzle example" } else { "your input" };
            let block = Block::bordered().title(format!(" Day {:02} · {source} · {status} ", v.day));
            let inner = block.inner(main);
            f.render_widget(block, main);
            v.vis.render(f, inner);
            " space play/pause · ← → step · e example/your input · r restart · q menu"
        }
    };
    f.render_widget(Paragraph::new(help_text).dark_gray(), help);
}

fn draw_menu(f: &mut Frame, app: &App, area: Rect) {
    let [list_area, detail_area] =
        Layout::horizontal([Constraint::Length(24), Constraint::Min(0)]).areas(area);

    let items: Vec<ListItem> = DAYS
        .iter()
        .zip(&app.results)
        .map(|(d, r)| {
            let mark = match r {
                Some(Ok(_)) => "✓",
                Some(Err(_)) => "✗",
                None => " ",
            };
            // ◆ = this day's input file is in inputs/.
            let input = if app::has_input(d.number) { " ◆" } else { "" };
            ListItem::new(format!("{mark} Day {:02}{input}", d.number))
        })
        .collect();
    let list = List::new(items)
        .block(Block::bordered().title(" AoC 2026 "))
        .highlight_style(Style::new().reversed())
        .highlight_symbol("▶ ");
    let mut state = ListState::default().with_selected(Some(app.selected));
    f.render_stateful_widget(list, list_area, &mut state);

    let day = app.day();
    let mut lines = match &app.results[app.selected] {
        None => vec![Line::from("Press Enter to run.")],
        Some(Err(e)) => vec![Line::from(e.as_str()).red()],
        Some(Ok(r)) => vec![part_line("Part 1", &r.part1), part_line("Part 2", &r.part2)],
    };
    if day.visual.is_some() || day.story.is_some() {
        lines.push(Line::from(""));
    }
    if day.visual.is_some() {
        lines.push(Line::from("Press v to see how it's solved, as a diagram.").dark_gray());
    }
    if day.story.is_some() {
        lines.push(Line::from("Press s for the story version, for christmas.").dark_gray());
    }
    let detail = Paragraph::new(lines).block(Block::bordered().title(format!(" {} ", day.title)));
    f.render_widget(detail, detail_area);
}

fn part_line<'a>(label: &'a str, p: &'a PartResult) -> Line<'a> {
    Line::from(vec![
        Span::from(format!("{label}: ")).bold(),
        Span::from(p.answer.as_str()).yellow(),
        Span::from(format!("   ({:.2?})", p.elapsed)).dark_gray(),
    ])
}
