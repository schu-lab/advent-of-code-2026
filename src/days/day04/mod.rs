//! Day 4: Perilous Pier
//!
//! Each line is a barcode of colours (r o y g b v), with `?` where a colour can't be read.
//! The printer takes a list of instructions and repeats it until the barcode is long enough.
//!   Part 1: for each barcode, the shortest instruction list whose output matches every
//!           readable colour. Add them up.
//!   Part 2: the newlines were a mistake. Join all the lines into one long barcode and
//!           answer the same question for it.
//!
//! Approach: an instruction list of length p prints position i with instruction i % p.
//! So positions 0, p, 2p, ... all come from one instruction, positions 1, p+1, 2p+1, ...
//! from the next, and so on. Length p works exactly when, inside each of those groups,
//! the readable colours all agree (a `?` agrees with anything). Try p = 1, 2, 3, ... and
//! stop at the first one that works. p = the barcode's length always works, since then
//! every group has only one position.
//!
//! In the TUI, on Day 04:
//!   v  watch each length being tried, with the barcode written in rows (tui.rs)
//!   s  the kids' story version, with Elsie and Pip the painting parrot (story.rs)

// The visualizations live next to this file; as child modules they can use our private functions.
mod story;
mod tui;

use super::Day;

pub const DAY: Day = Day {
    number: 4,
    title: "Day 4: Perilous Pier",
    part1: |input: &str| part1(input).to_string(),
    part2: |input: &str| part2(input).to_string(),
    example: EXAMPLE,
    visual: Some(tui::build),
    story: Some(story::build),
};

/// The small example from the puzzle text. Used by the tests and the TUI's "e" key.
/// Needs 3 + 2 + 5 + 4 + 1 + 1 = 16 instructions.
const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

fn parse(input: &str) -> Vec<&[u8]> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect()
}

/// Where an instruction list of length `p` first goes wrong, reading left to right.
///
/// Returns `Some((a, b))`: positions `a` and `b` are printed by the same instruction
/// (`a % p == b % p`) but need different colours. `a` is the first readable colour that
/// instruction had to print. `None` means length `p` works.
///
/// For each instruction we remember the first position that decided its colour
/// (`None` = only `?`s so far, so it could still be anything).
fn first_clash(barcode: &[u8], p: usize) -> Option<(usize, usize)> {
    let mut decided_by: Vec<Option<usize>> = vec![None; p];
    for (i, &c) in barcode.iter().enumerate() {
        if c == b'?' {
            continue;
        }
        match decided_by[i % p] {
            None => decided_by[i % p] = Some(i),
            Some(a) if barcode[a] != c => return Some((a, i)),
            Some(_) => {}
        }
    }
    None
}

/// Does repeating an instruction list of length `p` match every readable colour?
fn period_works(barcode: &[u8], p: usize) -> bool {
    first_clash(barcode, p).is_none()
}

/// The instruction list of length `p`: each instruction's colour is the first readable colour
/// it has to print. `None` means it only ever lands on `?`s, so any colour will do.
/// (If `p` doesn't work, this is the list that gets furthest before the first clash.)
fn instructions(barcode: &[u8], p: usize) -> Vec<Option<u8>> {
    let mut list = vec![None; p];
    for (i, &c) in barcode.iter().enumerate() {
        if c != b'?' && list[i % p].is_none() {
            list[i % p] = Some(c);
        }
    }
    list
}

/// How the visualizations draw each colour letter (`?` is grey), and its name in words.
fn colour(c: u8) -> (ratatui::style::Color, &'static str) {
    use ratatui::style::Color;
    match c {
        b'r' => (Color::Red, "red"),
        b'o' => (Color::Rgb(255, 140, 0), "orange"),
        b'y' => (Color::Yellow, "yellow"),
        b'g' => (Color::Green, "green"),
        b'b' => (Color::Rgb(80, 140, 255), "blue"),
        b'v' => (Color::Rgb(170, 90, 230), "violet"),
        _ => (Color::DarkGray, "unreadable"),
    }
}

/// One length we tried for a barcode, and where it went wrong (`None` = it worked).
#[derive(Clone, Copy)]
struct Try {
    p: usize,
    clash: Option<(usize, usize)>,
}

/// Every length tried for `barcode`, in order: 1, 2, 3, … up to the first one that works.
/// The visualizations replay these; the answer is the last one's `p`.
fn tries(barcode: &[u8]) -> Vec<Try> {
    let mut list = vec![];
    for p in 1..=barcode.len().max(1) {
        let clash = first_clash(barcode, p);
        list.push(Try { p, clash });
        if clash.is_none() {
            break;
        }
    }
    list
}

/// The fewest instructions that can print `barcode`. At least 1, even for an empty barcode.
fn fewest_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len().max(1))
        .find(|&p| period_works(barcode, p))
        .unwrap_or(barcode.len())
}

pub fn part1(input: &str) -> usize {
    parse(input).iter().map(|b| fewest_instructions(b)).sum()
}

/// Part 2: the newlines were a mistake; it's all one long barcode.
pub fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = parse(input).concat();
    fewest_instructions(&barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_example_barcode() {
        let expected = [3, 2, 5, 4, 1, 1];
        for (barcode, want) in parse(EXAMPLE).iter().zip(expected) {
            assert_eq!(fewest_instructions(barcode), want, "{}", String::from_utf8_lossy(barcode));
        }
    }

    #[test]
    fn clashes_and_instructions() {
        // o??v???y with 4: the 4th and 8th colours share an instruction but are v and y.
        assert_eq!(first_clash(b"o??v???y", 4), Some((3, 7)));
        assert_eq!(first_clash(b"o??v???y", 5), None);
        // ?rv with 2: the puzzle's own answer, "vr".
        assert_eq!(instructions(b"?rv", 2), vec![Some(b'v'), Some(b'r')]);
        // ??b????? with 2: the second instruction only ever lands on ?s.
        assert_eq!(instructions(b"??b?????", 2), vec![Some(b'b'), None]);
        // The tries for rgbrgbrgbr: 1 and 2 fail, 3 works.
        let t = tries(b"rgbrgbrgbr");
        assert_eq!(t.iter().map(|t| t.p).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert!(t[2].clash.is_none() && t[1].clash.is_some());
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    /// Part 2's own example from the puzzle text (different from part 1's).
    const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
