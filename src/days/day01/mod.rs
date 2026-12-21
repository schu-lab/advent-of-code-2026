//! Day 1: Dusty Shed
//!
//! The input is a list of container IDs, one per line.
//!   Part 1: multiply together the 3 IDs that appear MOST often.
//!   Part 2: multiply together the 3 IDs that appear LEAST often.
//!
//! Approach (it's like counting votes):
//!   1. parse:  turn each line of text into a number
//!   2. count:  tally how many times each ID appears
//!   3. sort:   rank the tally from most common to least common
//!   4. answer: part 1 multiplies the first three rows of that ranking, part 2 the last three
//!
//! In the TUI, on Day 01:
//!   v  watch these steps as a diagram (tui.rs)
//!   s  the kids' story version, with Elsie the Elf and the Christmas train (story.rs)

// The visualizations live next to this file. Because they're child modules, they can use
// this file's private functions (parse, counts_by_frequency) directly.
mod story;
mod tui;

// HashMap is Rust's dictionary type: it maps a key to a value. We use it as a tally sheet.
use std::collections::HashMap;

use super::Day;

/// How this day plugs into the TUI. `DAYS` in days/mod.rs lists one of these per day.
pub const DAY: Day = Day {
    number: 1,
    title: "Day 1: Dusty Shed",
    // The TUI wants functions that return text, so these small closures (`|input| ...`)
    // call our real functions and turn the number into a String.
    part1: |input: &str| part1(input).to_string(),
    part2: |input: &str| part2(input).to_string(),
    example: EXAMPLE,
    visual: Some(tui::build),
    story: Some(story::build),
};

/// The small example from the puzzle text. Used by the tests and by the TUI's "e" key.
const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

/// Step 1: text in, numbers out.
///
/// "57\n57\n55" becomes vec![57, 57, 55].
/// `u64` is an unsigned (never negative) 64-bit integer: plenty of room for IDs and for
/// the products we multiply them into later.
fn parse(input: &str) -> Vec<u64> {
    input
        .lines() // split the text at each newline
        .filter(|l| !l.trim().is_empty()) // skip blank lines (e.g. the last one)
        .map(|l| l.trim().parse().expect("each line should be a number")) // "57" -> 57
        .collect() // gather the results into a Vec (a growable list)
}

/// Steps 2 and 3: tally each ID, then rank them.
///
/// Returns (id, count) pairs, most common first. For the example:
///   [(57, 6), (43, 5), (76, 4), (78, 3), (45, 2), (55, 1)]
///
/// When two IDs have the same count, the smaller ID comes first. That doesn't change the
/// answers, but it keeps the order the same every run (a HashMap's order is random).
fn counts_by_frequency(ids: &[u64]) -> Vec<(u64, usize)> {
    // Step 2: count. One pass over the list, adding a mark to each ID's row.
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for &id in ids {
        // `entry(id)` finds this ID's row in the tally, `or_default()` creates it with a
        // count of 0 if this is the first time we've seen it, and `+= 1` adds a mark.
        *counts.entry(id).or_default() += 1;
    }

    // Step 3: sort. A HashMap has no order, so copy the rows into a Vec and sort that.
    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    // `a` and `b` are two (id, count) rows; `.0` is the id, `.1` is the count.
    // Comparing b to a (instead of a to b) sorts counts from highest to lowest.
    // `.then(...)` is the tie-breaker: equal counts are sorted by id, smallest first.
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked
}

/// Part 1: multiply together the three most common IDs.
pub fn part1(input: &str) -> u64 {
    let ranked = counts_by_frequency(&parse(input));

    // If 3rd and 4th place have the same count, "the three most common" would be ambiguous
    // and the answer would depend on how ties are broken. `debug_assert!` stops the program
    // if that ever happens (only in debug builds, which is what `cargo run` makes).
    // `ranked.get(2)` is like `ranked[2]` but returns None instead of crashing if the list is short.
    if let (Some(third), Some(fourth)) = (ranked.get(2), ranked.get(3)) {
        debug_assert!(third.1 != fourth.1, "tie for 3rd most common: {third:?} vs {fourth:?}");
    }

    ranked
        .iter() // walk the ranking from the top
        .take(3) // first three rows only
        .map(|&(id, _count)| id) // keep the ID, drop the count
        .product() // multiply them together
}

/// Part 2: multiply together the three least common IDs.
///
/// Same ranking as part 1, just read from the other end.
pub fn part2(input: &str) -> u64 {
    let ranked = counts_by_frequency(&parse(input));
    let n = ranked.len();

    // Same ambiguity check as part 1, at the bottom of the list.
    if n >= 4 {
        let (third_last, fourth_last) = (ranked[n - 3], ranked[n - 4]);
        debug_assert!(
            third_last.1 != fourth_last.1,
            "tie for 3rd least common: {third_last:?} vs {fourth_last:?}"
        );
    }

    ranked
        .iter()
        .rev() // walk the ranking from the bottom instead
        .take(3)
        .map(|&(id, _count)| id)
        .product()
}

// Tests only compile when you run `cargo test`. Each `#[test]` function checks our code
// against the example answers given in the puzzle text.
#[cfg(test)]
mod tests {
    use super::*; // bring everything from this file into the tests

    #[test]
    fn ranks_example() {
        let ranked = counts_by_frequency(&parse(EXAMPLE));
        assert_eq!(&ranked[..3], &[(57, 6), (43, 5), (76, 4)]);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276); // 57 × 43 × 76
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050); // 55 × 45 × 78
    }
}
