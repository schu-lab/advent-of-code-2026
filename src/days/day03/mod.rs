//! Day 3: Foggy Forest
//!
//! The map is a grid of trees (#) and ground (.). Count the squares whose four corners are
//! all trees. Squares of any size count, and they may overlap.
//!   Part 1: only squares lined up with the grid.
//!   Part 2: squares at any angle (tilted ones too).
//!
//! Approach: a square is decided by just ONE of its edges. Pick two trees, p and q: that's an
//! edge. Turn the step from p to q a quarter turn and take that step from both trees: those
//! are the other two corners. If they're both trees, it's a square.
//!
//! Every square has four edges, so trying every pair of trees would find each square four
//! times. Instead we only try edges that point one particular way (see `Rule`), and each
//! square has exactly one edge like that. The two parts differ only in which edges they try.
//!
//! In the TUI, on Day 03:
//!   v  watch the edges being tried on the map (tui.rs)
//!   s  the kids' story version, with Elsie and Glim the firefly (story.rs)

// The visualizations live next to this file; as child modules they can use our private functions.
mod story;
mod tui;

use super::Day;

pub const DAY: Day = Day {
    number: 3,
    title: "Day 3: Foggy Forest",
    part1: |input: &str| part1(input).to_string(),
    part2: |input: &str| part2(input).to_string(),
    example: EXAMPLE,
    visual: Some(tui::build),
    story: Some(story::build),
};

/// The small example from the puzzle text. Used by the tests and the TUI's "e" key.
/// Part 1 finds 5 squares here (four small, one big). Part 2 also finds a tilted one: the
/// diamond through the middle of each side.
const EXAMPLE: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

/// A spot on the map: (row, column), counting from 0 at the top left.
/// Signed (`i64`), because a corner we work out can land off the map, e.g. at column -2.
type Pos = (i64, i64);

/// Text in, grid of booleans out: `grid[row][col]` is true where there's a tree.
fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().bytes().map(|b| b == b'#').collect())
        .collect()
}

/// Every tree's position, in reading order (left to right, then top to bottom).
fn tree_positions(grid: &[Vec<bool>]) -> Vec<Pos> {
    let mut trees = vec![];
    for (r, line) in grid.iter().enumerate() {
        for (c, &tree) in line.iter().enumerate() {
            if tree {
                trees.push((r as i64, c as i64));
            }
        }
    }
    trees
}

/// Is there a tree at `pos`? Anything off the edge of the map counts as "no".
/// `.get()` returns None instead of panicking when the index is out of range.
fn is_tree(grid: &[Vec<bool>], (r, c): Pos) -> bool {
    if r < 0 || c < 0 {
        return false;
    }
    grid.get(r as usize).and_then(|line| line.get(c as usize)).copied().unwrap_or(false)
}

/// The four corners of the square that has p → q as an edge, in order around the square.
///
/// The step from p to q is (down, right). A quarter turn of it is (right, -down): for example
/// "3 right" becomes "3 down", and "3 right, 1 down" becomes "1 left, 3 down". Taking that
/// turned step from q and from p gives the other two corners.
fn square_from_edge(p: Pos, q: Pos) -> [Pos; 4] {
    let (down, right) = (q.0 - p.0, q.1 - p.1);
    let (turn_down, turn_right) = (right, -down);
    [
        p,
        q,
        (q.0 + turn_down, q.1 + turn_right),
        (p.0 + turn_down, p.1 + turn_right),
    ]
}

/// Which edges a part tries. Each square has exactly one edge of the chosen kind, so each
/// square is counted exactly once. (`Copy` lets us pass it around by value freely.)
#[derive(Clone, Copy, PartialEq)]
enum Rule {
    /// Part 1: the top edge, from its left tree to its right tree. Perfectly level.
    Level,
    /// Part 2: the edge that points right, and level or downhill. A square's four edges point
    /// four ways a quarter turn apart, and exactly one of them lands in that range.
    AnyAngle,
}

impl Rule {
    fn allows(self, p: Pos, q: Pos) -> bool {
        let (down, right) = (q.0 - p.0, q.1 - p.1);
        match self {
            Rule::Level => down == 0 && right > 0,
            Rule::AnyAngle => down >= 0 && right > 0,
        }
    }
}

/// One edge we tried: the square it would make, and whether all four corners were trees.
#[derive(Clone, Copy)]
struct Check {
    corners: [Pos; 4],
    found: bool,
}

/// Every edge a part tries, in order, each with its result. Both parts and the TUI use this.
///
/// `impl Iterator` means "some iterator; the caller doesn't need its exact type". The `'a`
/// says it borrows `grid` and `trees`, so it can't outlive them. `move` makes each closure
/// take its own copy of `p` / `rule` instead of borrowing them from the loop.
fn checks<'a>(grid: &'a [Vec<bool>], trees: &'a [Pos], rule: Rule) -> impl Iterator<Item = Check> + 'a {
    trees.iter().flat_map(move |&p| {
        trees
            .iter()
            .filter(move |&&q| rule.allows(p, q))
            .map(move |&q| {
                let corners = square_from_edge(p, q);
                // p and q are trees already; only the other two need looking at.
                let found = is_tree(grid, corners[2]) && is_tree(grid, corners[3]);
                Check { corners, found }
            })
    })
}

/// How many of a part's edges turned out to be squares.
fn count_squares(input: &str, rule: Rule) -> usize {
    let grid = parse(input);
    let trees = tree_positions(&grid);
    checks(&grid, &trees, rule).filter(|c| c.found).count()
}

/// Part 1: squares lined up with the grid.
pub fn part1(input: &str) -> usize {
    count_squares(input, Rule::Level)
}

/// Part 2: squares at any angle.
pub fn part2(input: &str) -> usize {
    count_squares(input, Rule::AnyAngle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_turn() {
        // A level edge 2 long: the square hangs straight down from it.
        assert_eq!(square_from_edge((0, 0), (0, 2)), [(0, 0), (0, 2), (2, 2), (2, 0)]);
        // 2 right, 1 down turns into 1 left, 2 down.
        assert_eq!(square_from_edge((0, 1), (1, 3)), [(0, 1), (1, 3), (3, 2), (2, 0)]);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 5);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 6);
    }

    #[test]
    fn maps_with_one_square() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
    }

    #[test]
    fn maps_with_two_squares() {
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
    }

    #[test]
    fn full_grid() {
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn part2_maps_with_one_square() {
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(
            part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            1
        );
    }

    #[test]
    fn part2_bigger_maps() {
        assert_eq!(
            part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            6
        );
        assert_eq!(
            part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(part2(&"#######\n".repeat(7)), 196);
    }
}
