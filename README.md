# Advent of Code 2026

My [Advent of Code 2026](https://adventofcode.com/2026) solutions, written to learn Rust and
terminal UIs with [Ratatui](https://ratatui.rs). Each puzzle is solved, then explained twice: as
an animated diagram and as a picture-book story for kids.

![The day picker](docs/images/menu.svg)

## Running it

```sh
cargo run          # open the day picker
cargo run -- 1     # print day 1's answers, no TUI
cargo test         # check every day against its puzzle examples
```

Puzzle inputs go in `inputs/day01.txt`, `inputs/day02.txt`, and so on. The folder is gitignored,
as Advent of Code asks.

| Key | Menu | Diagram or story |
|---|---|---|
| `↑` `↓` | choose a day | |
| `Enter` | run both parts | |
| `v` / `s` | open the diagram / story | |
| `space` | | play / pause |
| `←` `→` | | step back / forward |
| `e` | | switch between the puzzle example and your input |
| `r` | | restart |
| `q` | quit | back to the menu |

## Layout

```
src/
  main.rs        the TUI: menu, keys, drawing
  app.rs         shared state, and the Visual trait
  days/
    mod.rs       the Day struct and the list of days
    day01/
      mod.rs     the solution
      tui.rs     the diagram
      story.rs   the story
```

## A day's files

### `mod.rs`: the solution

Solves both parts, tests them against the puzzle's examples, and tells the TUI about the day:

```rust
mod story;
mod tui;

pub const DAY: Day = Day {
    number: 1,
    title: "Day 1: Dusty Shed",
    part1: |input: &str| part1(input).to_string(),
    part2: |input: &str| part2(input).to_string(),
    example: EXAMPLE,
    visual: Some(tui::build),   // None if there's no tui.rs
    story: Some(story::build),  // None if there's no story.rs
};

#[test]
fn part1_example() {
    assert_eq!(part1(EXAMPLE), 186276);
}
```

### `tui.rs`: the diagram

Walks through the approach one step at a time, in plain words. It calls the solution's own
functions, so what you watch is what runs.

![Day 1 diagram](docs/images/day01-diagram.svg)

### `story.rs`: the story

The same idea as a story for kids, starring Elsie the Elf.

![Day 1 story](docs/images/day01-story.svg)

Both files provide a `build` function that returns a `Visual`:

```rust
pub fn build(input: &str) -> Box<dyn Visual> {
    Box::new(Diagram::new(input))
}

impl Visual for Diagram {
    fn step(&mut self) -> bool { /* advance; false when done */ }
    fn render(&self, frame: &mut Frame, area: Rect) { /* draw */ }
}
```
