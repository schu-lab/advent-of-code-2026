# Advent of Code 2026

My [Advent of Code 2026](https://adventofcode.com/2026) solutions, in Rust.

This year the goal wasn't just to get the stars. It was to **learn Rust and how to build terminal
user interfaces (TUIs)** with [Ratatui](https://ratatui.rs). So every puzzle gets solved, then
*explained*. Each day comes with an animated diagram of how the solution works, and a
picture-book story version for kids.

![The day picker](docs/images/menu.svg)

## How each day works

Every day lives in its own folder, `src/days/dayNN/`, and is built from the same three files.
Day 3 is the example below. Its puzzle: a map of trees (`#`) and ground (`.`). Count the squares
whose four corners are all trees, first lined up with the grid (part 1), then at any angle (part 2).

| File | What it is | Open it with |
|---|---|---|
| `mod.rs` | The solution, with tests | `Enter` runs it |
| `tui.rs` | A diagram that steps through the approach | `v` |
| `story.rs` | A story version of the same idea for kids | `s` |

### `mod.rs`: the solution

The solution has `parse`, `part1` and `part2`, plus tests taken from the puzzle's examples. It
starts with a comment that explains the approach in plain words, and the code is commented for
someone learning Rust. For Day 3:

```rust
//! Approach: a square is decided by just ONE of its edges. Pick two trees, p and q: that's an
//! edge. Turn the step from p to q a quarter turn and take that step from both trees: those
//! are the other two corners. If they're both trees, it's a square.

/// The four corners of the square that has p → q as an edge, in order around the square.
fn square_from_edge(p: Pos, q: Pos) -> [Pos; 4] {
    let (down, right) = (q.0 - p.0, q.1 - p.1);
    let (turn_down, turn_right) = (right, -down);
    [p, q, (q.0 + turn_down, q.1 + turn_right), (p.0 + turn_down, p.1 + turn_right)]
}
```

Each part only tries edges that point one particular way, so each square is counted once.
Part 1 tries level edges, and part 2 tries any edge pointing right and level or downhill. That
makes part 1 just part 2 limited to level edges. Every example in the puzzle text becomes a test:

```rust
#[test]
fn part2_example() {
    assert_eq!(part2(EXAMPLE), 6); // 5 straight squares, plus one tilted diamond
}
```

`mod.rs` also registers the day with the TUI through its `DAY` constant, and declares `mod tui;`
and `mod story;`. As child modules, those two can call the solution's private functions
directly. The diagram doesn't copy the logic: what you watch is what actually runs.

### `tui.rs`: the diagram

The diagram steps through the approach. Each box and sentence says what's happening in
everyday words first, with the code's function name after it in grey (for example
"In code: square_from_edge()").

Press `e` to switch to the puzzle's small example, where every single step is shown. For Day 3,
each step tries one edge on the map:

- the two trees it picked turn yellow;
- the square they would make is outlined, green if all four corners are trees, red if not;
- a ✗ marks a missing corner;
- a sentence underneath reads, for example, "a step of 2 right, 2 down. Turned a quarter turn:
  2 left, 2 down…".

On your full input it fast-forwards in batches, and the map scrolls to follow along.

![Day 3 diagram: part 2 trying the tilted diamond on the example](docs/images/day03-diagram.svg)

### `story.rs`: the story

The story is a picture-book version of the same idea, made for kids. It always opens on the
puzzle's example. Elsie the Elf appears in every day's story. In Day 3 she's in a foggy forest,
and Glim the firefly flies around each square of trees, one side per step. The trees Glim visits
glow, and the fog clears around them. Then a wise owl hoots "squares can lean over too", and
Glim goes looking for tilted ones (part 2). A key beside the forest explains each symbol.

![Day 3 story: Glim flying the tilted square](docs/images/day03-story.svg)

### A few rules we stuck to

- **Everyday words first.** The code's function name comes second, for anyone who wants to look
  it up.
- **The small example is where you see everything.** On your full input, things fast-forward.
- **Tests come from the puzzle text**, before the real input gets run.
- **Inputs stay private.** `inputs/` is gitignored, as Advent of Code asks. The screenshots only
  show the puzzle examples.

## Running it

```sh
cargo run          # the TUI: pick a day, then Enter / v / s
cargo run -- 3     # just print day 3's answers (handy with println! debugging)
cargo test         # the puzzle examples, for every day
```

Put your puzzle input in `inputs/dayNN.txt` (for example `inputs/day03.txt`). A `◆` in the menu
means a day's input file is there.

| Key | In the menu | In a diagram or story |
|---|---|---|
| `↑` `↓` | choose a day | |
| `Enter` | run both parts | |
| `v` / `s` | open the diagram / story | |
| `space` | | play / pause |
| `←` `→` | | step back / forward |
| `e` | | switch between the puzzle example and your input |
| `r` | | restart |
| `q` | quit | back to the menu |

## Project layout

```
src/
  main.rs          the TUI shell: menu, keys, drawing (written once)
  app.rs           shared state and the `Visual` trait each diagram/story implements
  screenshots.rs   regenerates the README's images
  days/
    mod.rs         the list of days
    day01/         mod.rs · tui.rs · story.rs
    day02/         …
```

To add a day, fill in its `mod.rs`. Add `mod tui;` and `mod story;` when they exist, and point
`visual` / `story` in its `DAY` at their `build` functions.

## Regenerating the screenshots

The images are real frames from the TUI, drawn off-screen and saved as SVG:

```sh
cargo test screenshots -- --ignored
```

That writes `docs/images/*.svg`. To change which frames are captured, edit `SHOTS` in
`src/screenshots.rs`.
