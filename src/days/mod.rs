//! Each day lives in its own folder:
//!
//!   dayNN/mod.rs   the solution: parse, part1, part2, tests
//!   dayNN/tui.rs   optional diagram of the approach (declare it with `mod tui;` inside mod.rs)
//!   dayNN/story.rs optional kids' story version (declare it with `mod story;`)
//!
//! To add a day: create the folder, add `pub mod dayNN;` below, and add `dayNN::DAY` to `DAYS`.

use crate::app::Visual;

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

/// Everything the TUI needs to know about one day.
pub struct Day {
    pub number: u8,
    pub title: &'static str,
    pub part1: fn(&str) -> String,
    pub part2: fn(&str) -> String,
    /// The small example from the puzzle text ("" if not filled in yet).
    pub example: &'static str,
    /// Builds the diagram (`v` key) from an input. `None` if the day has no `tui.rs`.
    pub visual: Option<fn(&str) -> Box<dyn Visual>>,
    /// Builds the kids' story version (`s` key). `None` if the day has no `story.rs`.
    pub story: Option<fn(&str) -> Box<dyn Visual>>,
}

pub const DAYS: &[Day] = &[
    day01::DAY,
    day02::DAY,
    day03::DAY,
    day04::DAY,
    day05::DAY,
    day06::DAY,
    day07::DAY,
    day08::DAY,
    day09::DAY,
    day10::DAY,
    day11::DAY,
    day12::DAY,
];
