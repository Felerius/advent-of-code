use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use anyhow::{Context, Result, bail};
use ndarray::{Array2, ArrayRef2, ArrayView2, ShapeBuilder};
use register::register;
use utils::hash::FastHashMap;

type Pos = (usize, usize);

#[register]
fn run(input: &str) -> Result<(usize, usize)> {
    input
        .split("\n\n")
        .map(solve_case)
        .try_fold((1, 1), |(part1, part2), case| {
            let (case_part1, case_part2) = case?;
            anyhow::Ok((part1 * case_part1, part2 * case_part2))
        })
}

fn solve_case(input: &str) -> Result<(usize, usize)> {
    let Input {
        grid,
        robots,
        shelters,
    } = parse(input)?;

    let shelter_dist = calc_distances_from_shelter(&grid, &shelters);
    let part1 = robots.iter().map(|&pos| shelter_dist[pos]).sum();
    let part2 = solve_part2(&grid, &shelter_dist, &robots)?;

    anyhow::Ok((part1, part2))
}

fn calc_distances_from_shelter(grid: &ArrayView2<u8>, shelters: &[Pos]) -> Array2<usize> {
    let mut dist = Array2::from_elem(grid.dim(), usize::MAX);
    let mut queue: VecDeque<_> = shelters.iter().copied().collect();
    for &pos in shelters {
        dist[pos] = 0;
    }

    while let Some(pos) = queue.pop_front() {
        for pos2 in neighbors(pos) {
            if grid[pos2] != b'#' && dist[pos2] == usize::MAX {
                dist[pos2] = dist[pos] + 1;
                queue.push_back(pos2);
            }
        }
    }

    dist
}

fn solve_part2(
    grid: &ArrayView2<u8>,
    shelter_dist: &ArrayRef2<usize>,
    robots: &[Pos],
) -> Result<usize> {
    let lower_bound = |state: &[Pos]| {
        state
            .iter()
            .map(|&pos| shelter_dist[pos])
            .max()
            .unwrap_or_default()
    };

    let mut queue = BinaryHeap::from_iter([(Reverse(lower_bound(robots)), 0, robots.to_vec())]);
    let mut seen = FastHashMap::from_iter([(robots.to_vec(), 0)]);
    while let Some((_, dist, state)) = queue.pop() {
        if state.iter().all(|&p| grid[p] == b'S') {
            return Ok(dist);
        }
        if dist > seen[&state] {
            continue;
        }

        for i in 0..4 {
            let new_state: Vec<_> = state
                .iter()
                .map(|&pos| {
                    let neighbor = neighbors(pos)[i];
                    if grid[neighbor] == b'#' {
                        pos
                    } else {
                        neighbor
                    }
                })
                .collect();

            let best_dist = seen.entry(new_state.clone()).or_insert(usize::MAX);
            if dist + 1 < *best_dist {
                *best_dist = dist + 1;
                let lb = lower_bound(&new_state);
                queue.push((Reverse(dist + 1 + lb), dist + 1, new_state));
            }
        }
    }

    bail!("part 2 not solvable");
}

fn neighbors((y, x): Pos) -> [Pos; 4] {
    [(y - 1, x), (y, x - 1), (y, x + 1), (y + 1, x)]
}

fn parse(input: &str) -> Result<Input<'_>> {
    let height = input.lines().count();
    let width = input.len() / height;
    let shape = (height, width).strides((width + 1, 1));
    let grid = ArrayView2::from_shape(shape, input.as_bytes()).context("input not a rect?")?;
    let positions = |ch| {
        grid.indexed_iter()
            .filter(|&(_, &c)| c == ch)
            .map(|(pos, _)| pos)
            .collect()
    };
    let robots = positions(b'@');
    let shelters = positions(b'S');
    Ok(Input {
        grid,
        robots,
        shelters,
    })
}

struct Input<'a> {
    grid: ArrayView2<'a, u8>,
    robots: Vec<Pos>,
    shelters: Vec<Pos>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test() {
        let (part1, part2) = run(INPUT).unwrap();
        assert_eq!(part1, 48_384);
        assert_eq!(part2, 21 * 16 * 34);
    }
}
