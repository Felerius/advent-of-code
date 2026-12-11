use std::{
    cmp::Ordering,
    collections::{BinaryHeap, VecDeque},
};

use anyhow::{Context, Result, bail, ensure};
use ndarray::{Array2, ArrayRef2, ArrayView2, ShapeBuilder};
use register::register;
use utils::hash::FastHashMap;

#[register]
fn run(input: &str) -> Result<(u64, u64)> {
    input
        .split("\n\n")
        .map(solve_case)
        .try_fold((1, 1), |(part1, part2), case| {
            let (case_part1, case_part2) = case?;
            anyhow::Ok((part1 * u64::from(case_part1), part2 * u64::from(case_part2)))
        })
}

fn solve_case(input: &str) -> Result<(u16, u16)> {
    let Input {
        grid,
        robots,
        shelters,
    } = parse(input)?;

    let shelter_dist = calc_distances_from_shelter(&grid, &shelters);
    let part1 = robots.iter().map(|&pos| shelter_dist[pos.idx()]).sum();
    let part2 = solve_part2(&grid, &shelter_dist, &robots)?;

    anyhow::Ok((part1, part2))
}

fn calc_distances_from_shelter(grid: &ArrayView2<u8>, shelters: &[Pos]) -> Array2<u16> {
    let mut dist = Array2::from_elem(grid.dim(), u16::MAX);
    let mut queue: VecDeque<_> = shelters.iter().copied().collect();
    for &pos in shelters {
        dist[pos.idx()] = 0;
    }

    while let Some(pos) = queue.pop_front() {
        for pos2 in pos.neighbors() {
            if grid[pos2.idx()] != b'#' && dist[pos2.idx()] == u16::MAX {
                dist[pos2.idx()] = dist[pos.idx()] + 1;
                queue.push_back(pos2);
            }
        }
    }

    dist
}

fn solve_part2(
    grid: &ArrayView2<u8>,
    shelter_dist: &ArrayRef2<u16>,
    robots: &[Pos],
) -> Result<u16> {
    let inner = match robots.len() {
        ..=2 => solve_part2_inner::<2>,
        3..=4 => solve_part2_inner::<4>,
        5..=8 => solve_part2_inner::<8>,
        9..=16 => solve_part2_inner::<16>,
        _ => bail!("only works for up to 16 robots"),
    };
    inner(grid, shelter_dist, robots)
}

fn solve_part2_inner<const N: usize>(
    grid: &ArrayView2<u8>,
    shelter_dist: &ArrayRef2<u16>,
    robots: &[Pos],
) -> Result<u16> {
    let n = robots.len();
    let lower_bound = |robots: [Pos; N]| {
        robots[..n]
            .iter()
            .map(|&pos| shelter_dist[pos.idx()])
            .max()
            .unwrap_or_default()
    };

    let mut robots_array = [Pos::default(); N];
    robots_array[..n].copy_from_slice(robots);
    let initial_state = AStarState {
        dist_plus_lower_bound: lower_bound(robots_array),
        dist: 0,
        robots: robots_array,
    };

    let mut queue = BinaryHeap::from_iter([initial_state]);
    let mut seen = FastHashMap::from_iter([(initial_state.robots, 0)]);
    while let Some(state) = queue.pop() {
        if state.robots[..n].iter().all(|&p| grid[p.idx()] == b'S') {
            return Ok(state.dist);
        }
        if state.dist > seen[&state.robots] {
            continue;
        }

        for i in 0..4 {
            let mut new_state = state;
            let mut changed = false;
            for pos in &mut new_state.robots[..n] {
                let neighbor = pos.neighbors()[i];
                if grid[neighbor.idx()] != b'#' {
                    *pos = neighbor;
                    changed = true;
                }
            }

            new_state.dist += 1;
            new_state.dist_plus_lower_bound = new_state.dist + lower_bound(new_state.robots);
            if !changed {
                continue;
            }

            let best_dist = seen.entry(new_state.robots).or_insert(u16::MAX);
            if new_state.dist < *best_dist {
                *best_dist = new_state.dist;
                queue.push(new_state);
            }
        }
    }

    bail!("part 2 not solvable");
}

#[derive(Debug, Clone, Copy)]
struct AStarState<const N: usize> {
    dist_plus_lower_bound: u16,
    dist: u16,
    robots: [Pos; N],
}

impl<const N: usize> PartialEq for AStarState<N> {
    fn eq(&self, other: &Self) -> bool {
        self.dist_plus_lower_bound == other.dist_plus_lower_bound && self.dist == other.dist
    }
}

impl<const N: usize> Eq for AStarState<N> {}

impl<const N: usize> PartialOrd for AStarState<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<const N: usize> Ord for AStarState<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.dist_plus_lower_bound
            .cmp(&other.dist_plus_lower_bound)
            .reverse()
            .then_with(|| self.dist.cmp(&other.dist))
    }
}

fn parse(input: &str) -> Result<Input<'_>> {
    let height = input.lines().count();
    let width = input.len() / height;
    let shape = (height, width).strides((width + 1, 1));
    let grid = ArrayView2::from_shape(shape, input.as_bytes()).context("input not a rect?")?;
    ensure!(
        width < 256 && height < 256,
        "implementation assumes small inputs"
    );

    let positions = |ch| {
        grid.indexed_iter()
            .filter(|&(_, &c)| c == ch)
            .map(|(pos, _)| Pos::new(pos))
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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Pos(u16);

impl Pos {
    fn new((y, x): (usize, usize)) -> Self {
        debug_assert!(u8::try_from(y).is_ok() && u8::try_from(x).is_ok());
        Self((y as u16) << 8 | x as u16)
    }

    fn neighbors(self) -> [Self; 4] {
        let z = self.0;
        [Self(z - 256), Self(z - 1), Self(z + 1), Self(z + 256)]
    }

    fn idx(self) -> (usize, usize) {
        (usize::from(self.0 >> 8), usize::from(self.0 & 0xFF))
    }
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
