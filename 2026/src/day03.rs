use anyhow::{Context, Result};
use itertools::Itertools;
use ndarray::{ArrayView2, ShapeBuilder};
use register::register;

#[register]
fn run(input: &str) -> Result<(usize, usize)> {
    let width = input.lines().next().context("empty input")?.len();
    let height = input.len().div_ceil(width + 1);
    let shape = (height, width).strides((width + 1, 1));
    let grid = ArrayView2::from_shape(shape, input.as_bytes()).context("invalid input shape")?;

    let trees: Vec<_> = grid
        .indexed_iter()
        .filter(|&(_, &b)| b == b'#')
        .map(|(i, _)| i)
        .collect();

    let (part1, part2) = trees
        .iter()
        .array_combinations()
        .filter(|&[(_, x1), (_, x2)]| x2 <= x1)
        .filter_map(|[&(y1, x1), &(y2, x2)]| {
            // p1 is the top left corner (lexicographically minimal). Given
            // that, there is a unique corner p2 that is lower (y2 > y1) and
            // either further left (x2 < x1), if the square is rotated, or on
            // the same x value, if it is not.
            //
            // Since the corners are uniquely identified under these
            // restrictions, we do not double count any squares.
            debug_assert!(
                y2 > y1,
                "array_combinations ensures (y1,x1) < (y2,x2),\
                    x2 <= x1 filter makes y1 == y2 impossible"
            );

            let dy = y2 - y1;
            let dx = x1 - x2;
            let p3 = (y2 + dx, x2 + dy);
            let p4 = (y1 + dx, x1 + dy);
            (grid.get(p3) == Some(&b'#') && grid.get(p4) == Some(&b'#')).then_some(x1 == x2)
        })
        .fold((0, 0), |(part1, part2), is_part1| {
            (part1 + usize::from(is_part1), part2 + 1)
        });

    Ok((part1, part2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES1: &[(&str, usize)] = &[
        ("#...#\n.....\n.....\n.....\n#...#\n", 1),
        (".#..#\n.....\n.....\n.#..#\n.....\n", 1),
        (".....\n.....\n.##..\n.##..\n.....\n", 1),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1),
        ("#..#\n.##.\n.##.\n#..#\n", 2),
        ("#...#\n.....\n..#.#\n.....\n#.#.#\n", 2),
        (
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
            2,
        ),
        (".##..\n.##.#\n.....\n#.##.\n..##.\n", 2),
        ("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5),
        ("#####\n#####\n#####\n#####\n#####\n", 30),
    ];

    const CASES2: &[(&str, usize)] = &[
        ("#...#\n.....\n.....\n.....\n#...#\n", 1),
        (".#...\n....#\n.....\n#....\n...#.\n", 1),
        ("..#..\n.....\n#...#\n.....\n..#..\n", 1),
        (
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
            1,
        ),
        (
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
            6,
        ),
        (
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
            6,
        ),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 5),
        (
            "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
            196,
        ),
    ];

    #[test]
    fn test_part1() {
        for &(input, expected) in CASES1 {
            assert_eq!(run(input).unwrap().0, expected, "input:\n\n{input}");
        }
    }

    #[test]
    fn test_part2() {
        for &(input, expected) in CASES2 {
            assert_eq!(run(input).unwrap().1, expected, "input:\n\n{input}");
        }
    }
}
