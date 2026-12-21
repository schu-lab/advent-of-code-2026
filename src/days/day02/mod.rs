//! Day 2: Fulminating Farmland
//!
//! A robot walks along an endless row of waypoints coloured r o y g b v, repeating forever.
//! It starts on a red one. Its program is a string of colour letters; for each letter it
//! walks forward to the NEXT waypoint of that colour.
//!   Part 1: how far does it walk in total?
//!   Part 2: same, but first reorder the program so each move is the longest one available.
//!
//! Approach: we never need the endless row itself, only "which colour am I standing on?".
//! Number the colours r=0, o=1, y=2, g=3, b=4, v=5. Going from colour `from` to colour `to`
//! is a distance of (to - from) steps, wrapped around the circle of 6... except that the
//! same colour is a full lap (6), not 0, because the robot must move to the *next* one.
//!
//! In the TUI, on Day 02:
//!   v  watch both parts on a colour wheel (tui.rs)
//!   s  the kids' story version, with Elsie and Sprout the farm robot (story.rs)

// The visualizations live next to this file; as child modules they can use our private functions.
mod story;
mod tui;

use super::Day;

pub const DAY: Day = Day {
    number: 2,
    title: "Day 2: Fulminating Farmland",
    part1: |input: &str| part1(input).to_string(),
    part2: |input: &str| part2(input).to_string(),
    example: EXAMPLE,
    visual: Some(tui::build),
    story: Some(story::build),
};

/// The small example from the puzzle text. Used by the tests and the TUI's "e" key.
const EXAMPLE: &str = "obbvb";

/// The repeating pattern of waypoint colours, in order.
/// `b"..."` is a byte string: each letter is a `u8`, which is handy for comparing to input bytes.
const COLOURS: &[u8; 6] = b"roygbv";

/// Text in, colour numbers out: "obbvb" becomes vec![1, 4, 4, 5, 4].
///
/// Whitespace (like a trailing newline) is skipped. Any other unknown letter is a bug, so we panic.
fn parse(input: &str) -> Vec<u64> {
    input
        .bytes() // walk the text one byte (letter) at a time
        .filter(|c| !c.is_ascii_whitespace())
        .map(|c| {
            // `position` finds where this letter sits in "roygbv", e.g. b'y' -> Some(2).
            let i = COLOURS
                .iter()
                .position(|&colour| colour == c)
                .unwrap_or_else(|| panic!("unknown colour {:?}", c as char));
            i as u64
        })
        .collect()
}

/// How far the robot walks from a waypoint of colour `from` to the next one of colour `to`.
///
/// Always between 1 and 6. The "- 1 ... + 1" trick is what turns "same colour" into 6:
///   from r(0) to o(1): (1 + 6 - 0 - 1) % 6 + 1 = 0 + 1 = 1
///   from r(0) to r(0): (0 + 6 - 0 - 1) % 6 + 1 = 5 + 1 = 6
/// (We add 6 before subtracting so the number never goes below zero: `u64` can't be negative.)
fn distance(from: u64, to: u64) -> u64 {
    (to + 6 - from - 1) % 6 + 1
}

/// Total distance for following `program` in order, starting on red. Used by both parts.
///
/// `&[u64]` is a "slice": a borrowed view of a list, so we can read it without copying it.
fn total_distance(program: &[u64]) -> u64 {
    let mut here = 0; // start on red
    let mut total = 0;
    for &target in program {
        total += distance(here, target);
        here = target; // the robot is now standing on the colour it just went to
    }
    total
}

/// Count how many of each colour the program has: `[r, o, y, g, b, v]`.
fn tally(program: &[u64]) -> [u64; 6] {
    let mut counts = [0u64; 6]; // one counter per colour, all starting at 0
    for &c in program {
        counts[c as usize] += 1;
    }
    counts
}

/// Part 2's trick: reorder the program so every move is as long as possible.
///
/// Only the number of each letter matters, not their order, so we keep a tally:
/// `left[c]` = how many `c` instructions are still unused.
///
/// Standing on colour `here`, the distances to each colour are:
///   here itself -> 6 (a full lap), one colour back -> 5, two back -> 4, ... one ahead -> 1.
/// So the best pick is the first colour with letters left, checking from `here` and going
/// BACKWARDS around the circle. That's the `(0..6).map(...).find(...)` below.
fn rearrange(program: &[u64]) -> Vec<u64> {
    let mut left = tally(program);
    let mut here = 0; // start on red
    let mut order = Vec::with_capacity(program.len());
    // Each pass through this loop uses up one instruction. `loop` runs until we `break`.
    loop {
        // Look at `here`, then one colour back, two back, ... (+ 6 keeps it from going negative).
        // `find` stops at the first colour that still has letters; None if all are used up.
        let next = (0..6)
            .map(|back| (here + 6 - back) % 6)
            .find(|&c| left[c as usize] > 0);
        let Some(target) = next else { break };

        left[target as usize] -= 1;
        order.push(target);
        here = target;
    }
    order
}

/// Part 1: total distance walked, starting on red.
pub fn part1(input: &str) -> u64 {
    total_distance(&parse(input))
}

/// Part 2: the same walk, but on the rearranged program.
pub fn part2(input: &str) -> u64 {
    total_distance(&rearrange(&parse(input)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_examples() {
        assert_eq!(distance(0, 1), 1); // red -> orange: right next door
        assert_eq!(distance(1, 4), 3); // orange -> blue
        assert_eq!(distance(4, 4), 6); // blue -> blue: a full lap
        assert_eq!(distance(5, 4), 5); // violet -> blue: wrap around past red
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part1_more_examples() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn rearrange_examples() {
        assert_eq!(rearrange(&parse("rybryb")), parse("rrbbyy"));
        assert_eq!(rearrange(&parse("vrvbvg")), parse("rvvvbg"));
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32); // rearranged to rrbbyy
        assert_eq!(part2("vrvbvg"), 33); // rearranged to rvvvbg
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
