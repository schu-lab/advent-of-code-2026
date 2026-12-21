//! Shared app state. Written once; you shouldn't need to touch this per day.

use std::time::{Duration, Instant};

use ratatui::{layout::Rect, Frame};

use crate::days::{Day, DAYS};

/// Implement this in a day's `tui.rs` to animate its puzzle.
/// The struct should own everything it needs (parse the input in the constructor).
pub trait Visual {
    /// Advance one step. Return `false` once there is nothing left to do.
    fn step(&mut self) -> bool;
    /// Draw the current state into `area`.
    fn render(&self, frame: &mut Frame, area: Rect);
    /// How long to wait before the next step while playing.
    fn interval(&self) -> Duration {
        Duration::from_millis(50)
    }
}

pub struct PartResult {
    pub answer: String,
    pub elapsed: Duration,
}

pub struct Results {
    pub part1: PartResult,
    pub part2: PartResult,
}

pub struct VisualState {
    pub day: u8,
    pub vis: Box<dyn Visual>,
    /// Running on the puzzle's small example instead of your input.
    pub example: bool,
    /// Kept so the visualization can be rebuilt to step backwards.
    input: String,
    make: fn(&str) -> Box<dyn Visual>,
    /// How many steps have been taken since the start.
    steps: usize,
    pub playing: bool,
    pub finished: bool,
    pub last_step: Instant,
}

pub enum Screen {
    Menu,
    Visual(VisualState),
}

pub struct App {
    pub selected: usize,
    pub results: Vec<Option<Result<Results, String>>>,
    pub screen: Screen,
    pub quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            selected: 0,
            results: DAYS.iter().map(|_| None).collect(),
            screen: Screen::Menu,
            quit: false,
        }
    }

    pub fn day(&self) -> &'static Day {
        &DAYS[self.selected]
    }

    pub fn next(&mut self) {
        self.selected = (self.selected + 1) % DAYS.len();
    }

    pub fn prev(&mut self) {
        self.selected = (self.selected + DAYS.len() - 1) % DAYS.len();
    }

    pub fn run_selected(&mut self) {
        self.results[self.selected] = Some(solve(self.day()));
    }

    /// Open the selected day's diagram (`v`), on your input.
    pub fn open_visual(&mut self) {
        if let Some(make) = self.day().visual {
            self.open(make, false);
        }
    }

    /// Open the selected day's story mode (`s`), on the puzzle's example if there is one.
    pub fn open_story(&mut self) {
        let day = self.day();
        if let Some(make) = day.story {
            self.open(make, !day.example.is_empty());
        }
    }

    /// Start a visualization, on your input or on the puzzle's example.
    fn open(&mut self, make: fn(&str) -> Box<dyn Visual>, example: bool) {
        let day = self.day();
        let input = if example {
            if day.example.is_empty() {
                return;
            }
            day.example.to_string()
        } else {
            match load_input(day.number) {
                Ok(input) => input,
                Err(e) => {
                    self.results[self.selected] = Some(Err(e));
                    self.screen = Screen::Menu;
                    return;
                }
            }
        };
        self.screen = Screen::Visual(VisualState {
            day: day.number,
            vis: make(&input),
            example,
            input,
            make,
            steps: 0,
            playing: false,
            finished: false,
            last_step: Instant::now(),
        });
    }

    pub fn toggle_example(&mut self) {
        if let Screen::Visual(v) = &self.screen {
            let (make, example) = (v.make, !v.example);
            self.open(make, example);
        }
    }

    pub fn restart(&mut self) {
        if let Screen::Visual(v) = &self.screen {
            let (make, example) = (v.make, v.example);
            self.open(make, example);
        }
    }

    /// How long the event loop may wait for a key before it needs to redraw.
    pub fn poll_timeout(&self) -> Duration {
        match &self.screen {
            Screen::Visual(v) if v.playing && !v.finished => {
                v.vis.interval().saturating_sub(v.last_step.elapsed())
            }
            _ => Duration::from_millis(250),
        }
    }

    pub fn toggle_play(&mut self) {
        if let Screen::Visual(v) = &mut self.screen {
            v.playing = !v.playing;
        }
    }

    pub fn step_visual(&mut self) {
        if let Screen::Visual(v) = &mut self.screen {
            if !v.finished {
                v.finished = !v.vis.step();
                v.steps += 1;
                v.last_step = Instant::now();
            }
        }
    }

    /// Go back one step. Visualizations only know how to move forward, so this rebuilds
    /// from the start and replays every step but the last. Also pauses playback.
    pub fn step_back(&mut self) {
        if let Screen::Visual(v) = &mut self.screen {
            if v.steps == 0 {
                return;
            }
            let target = v.steps - 1;
            let mut vis = (v.make)(&v.input);
            for _ in 0..target {
                vis.step();
            }
            v.vis = vis;
            v.steps = target;
            v.finished = false;
            v.playing = false;
            v.last_step = Instant::now();
        }
    }

    /// Called once per loop iteration; advances the animation when the next step is due.
    pub fn tick(&mut self) {
        let due = matches!(&self.screen, Screen::Visual(v)
            if v.playing && !v.finished && v.last_step.elapsed() >= v.vis.interval());
        if due {
            self.step_visual();
        }
    }
}

/// Where a day's puzzle input lives: inputs/dayNN.txt in the project folder.
pub fn input_path(day: u8) -> String {
    format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"))
}

/// True if that day's input file is there (checked each time, so a newly added file shows up).
pub fn has_input(day: u8) -> bool {
    std::path::Path::new(&input_path(day)).is_file()
}

pub fn load_input(day: u8) -> Result<String, String> {
    let path = input_path(day);
    std::fs::read_to_string(&path)
        // Normalize Windows line endings so parsers only have to handle '\n'.
        .map(|s| s.replace("\r\n", "\n"))
        .map_err(|e| format!("Couldn't read {path}: {e}"))
}

pub fn solve(day: &Day) -> Result<Results, String> {
    let input = load_input(day.number)?;
    Ok(Results {
        part1: time(day.part1, &input),
        part2: time(day.part2, &input),
    })
}

fn time(f: fn(&str) -> String, input: &str) -> PartResult {
    let start = Instant::now();
    let answer = f(input);
    PartResult {
        answer,
        elapsed: start.elapsed(),
    }
}
