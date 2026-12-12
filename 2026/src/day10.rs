use std::{
    cmp::Ordering,
    collections::{BinaryHeap, VecDeque},
};

use anyhow::{Context, Result, bail, ensure};
use ndarray::{Array2, ArrayView2, ShapeBuilder};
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
    let graphs = parse(input)?;
    let part1 = graphs.iter().map(|g| g.shelter_dist[idx(g.robot)]).sum();
    let part2 = solve_part2(&graphs)?;

    anyhow::Ok((part1, part2))
}

fn solve_part2(graphs: &[RobotGraph]) -> Result<u16> {
    let inner = match graphs.len() {
        ..=2 => solve_part2_inner::<2>,
        3..=4 => solve_part2_inner::<4>,
        5..=8 => solve_part2_inner::<8>,
        9..=16 => solve_part2_inner::<16>,
        _ => bail!("only works for up to 16 robots"),
    };
    inner(graphs)
}

fn solve_part2_inner<const N: usize>(graphs: &[RobotGraph]) -> Result<u16> {
    let mut initial_state = AStarState {
        dist_plus_lower_bound: 0,
        dist: 0,
        robots: [0; N],
    };
    for (v, graph) in initial_state.robots.iter_mut().zip(graphs) {
        *v = graph.robot;
        initial_state.dist_plus_lower_bound = initial_state
            .dist_plus_lower_bound
            .max(graph.shelter_dist[idx(*v)]);
    }

    let mut queue = BinaryHeap::from_iter([initial_state]);
    let mut dist = FastHashMap::from_iter([(initial_state.robots, 0)]);
    let mut stats = Stats::default();
    while let Some(state) = queue.pop() {
        stats.report_pop();
        if state.robots == [0; N] {
            stats.report(dist.len());
            return Ok(state.dist);
        }

        stats.report_hash_lookup();
        if state.dist > dist[&state.robots] {
            stats.report_stale_pop();
            continue;
        }

        for i in 0..4 {
            let mut new_robots = state.robots;
            let mut new_lower_bound = 0;
            let mut changed = false;
            for (v, graph) in new_robots.iter_mut().zip(graphs) {
                if graph.adj[idx(*v)][i] != u16::MAX {
                    *v = graph.adj[idx(*v)][i];
                    changed = true;
                }
                new_lower_bound = new_lower_bound.max(graph.shelter_dist[idx(*v)]);
            }

            if !changed {
                stats.report_unchanged_skip();
                continue;
            }

            stats.report_hash_lookup();
            let best_dist = dist.entry(new_robots).or_insert(u16::MAX);
            if state.dist + 1 < *best_dist {
                stats.report_push();
                *best_dist = state.dist + 1;
                queue.push(AStarState {
                    dist_plus_lower_bound: state.dist + 1 + new_lower_bound,
                    dist: state.dist + 1,
                    robots: new_robots,
                });
            }
        }
    }

    bail!("part 2 not solvable");
}

#[derive(Debug, Clone, Copy)]
struct AStarState<const N: usize> {
    dist_plus_lower_bound: u16,
    dist: u16,
    robots: [u16; N],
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

#[derive(Debug, Default)]
#[cfg_attr(not(debug_assertions), expect(dead_code))]
struct Stats {
    pops: usize,
    pops_stale: usize,
    pushes: usize,
    state_space: usize,
    unchanged_skips: usize,
    hash_lookups: usize,
}

#[cfg(debug_assertions)]
impl Stats {
    fn report_pop(&mut self) {
        self.pops += 1;
    }

    fn report_stale_pop(&mut self) {
        self.pops_stale += 1;
    }

    fn report_push(&mut self) {
        self.pushes += 1;
    }

    fn report_unchanged_skip(&mut self) {
        self.unchanged_skips += 1;
    }

    fn report_hash_lookup(&mut self) {
        self.hash_lookups += 1;
    }

    fn report(mut self, state_space: usize) {
        self.state_space = state_space;
        eprintln!("{self:#?}");
    }
}

#[cfg(not(debug_assertions))]
impl Stats {
    fn report_pop(&mut self) {}
    fn report_stale_pop(&mut self) {}
    fn report_push(&mut self) {}
    fn report_unchanged_skip(&mut self) {}
    fn report_hash_lookup(&mut self) {}
    fn report(self, _: usize) {}
}

fn parse(input: &str) -> Result<Vec<RobotGraph>> {
    let height = input.lines().count();
    let width = input.len() / height;
    let shape = (height, width).strides((width + 1, 1));
    let grid = ArrayView2::from_shape(shape, input.as_bytes()).context("input not a rect?")?;

    let mut node = Array2::from_elem((height, width), u16::MAX);
    let mut queue = VecDeque::new();
    grid.indexed_iter()
        .filter(|&(_, &b)| b == b'S')
        .map(|(shelter_pos, _)| {
            ensure!(
                node[shelter_pos] == u16::MAX,
                "robots must be in separate labyrinths"
            );

            node[shelter_pos] = 0;
            queue.push_back(shelter_pos);
            let mut adj = vec![[u16::MAX; 4]];
            let mut shelter_dist = vec![0];
            let mut robot = u16::MAX;
            while let Some((y, x)) = queue.pop_front() {
                let v = node[(y, x)];
                if grid[(y, x)] == b'@' {
                    robot = v;
                }

                let neighbors = [(y - 1, x), (y, x - 1), (y, x + 1), (y + 1, x)];
                for (i, pos) in neighbors.into_iter().enumerate() {
                    adj[idx(v)][i] = if grid[pos] == b'#' {
                        u16::MAX
                    } else if node[pos] != u16::MAX {
                        node[pos]
                    } else {
                        node[pos] = u16::try_from(adj.len())
                            .ok()
                            .filter(|&v2| v2 != u16::MAX)
                            .context("too many nodes in robot graph")?;
                        adj.push([u16::MAX; 4]);
                        shelter_dist.push(shelter_dist[idx(v)] + 1);
                        queue.push_back(pos);
                        node[pos]
                    }
                }
            }

            ensure!(robot != u16::MAX, "did not find robot for shelter");
            Ok(RobotGraph {
                adj,
                shelter_dist,
                robot,
            })
        })
        .collect()
}

/// Graph for a single robot.
///
/// Enforces `n < u16::MAX`, and uses `u16::MAX` for non-existent neighbors.
/// Shelter is always node zero.
#[derive(Debug)]
struct RobotGraph {
    adj: Vec<[u16; 4]>,
    shelter_dist: Vec<u16>,
    robot: u16,
}

fn idx(i: impl Into<usize>) -> usize {
    i.into()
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
