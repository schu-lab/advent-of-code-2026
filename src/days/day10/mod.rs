use super::Day;

pub const DAY: Day = Day {
    number: 10,
    title: "Day 10",
    part1: |input: &str| part1(input).to_string(),
    part2: |input: &str| part2(input).to_string(),
    example: EXAMPLE,
    visual: None, // add a tui.rs next to this file and point this at its build function
    story: None,  // same for a story.rs
};

/// The small example from the puzzle text. Used by the tests and the TUI's "e" key.
const EXAMPLE: &str = "\
";

fn parse(input: &str) -> Vec<&str> {
    input.lines().filter(|l| !l.trim().is_empty()).collect()
}

pub fn part1(input: &str) -> i64 {
    let _lines = parse(input);
    0 // TODO
}

pub fn part2(input: &str) -> i64 {
    let _lines = parse(input);
    0 // TODO
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "fill in EXAMPLE and the expected answer"]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "fill in EXAMPLE and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
