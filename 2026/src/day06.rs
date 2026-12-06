use std::{collections::VecDeque, iter::zip};

use anyhow::{Context, Result, ensure};
use arrayvec::ArrayVec;
use itertools::Itertools;
use register::register;

type Neighbors = ArrayVec<usize, 4>;

#[register]
fn run(input: &str) -> Result<(usize, String)> {
    // Light id 2026 gets remapped to index 1680
    solve(input, 41, [(47, 30), (29, 59), (56, 35)], 1680)
}

fn solve(
    input: &str,
    n: usize,
    fixed_positions: [(i32, i32); 3],
    part2_index: usize,
) -> Result<(usize, String)> {
    let adj = parse(input, n)?;
    let corners = find_corners(&adj)?;

    // We take any corner and declare it to be at (0, 0) in our own coordinate
    // system. Then we take any adjacent corner (distance of n - 1) and declare
    // it to be at (0, n - 1). We know that for any node, the distance from the
    // (0, 0) corner to it is y + x, and the distance from the (0, n - 1)
    // corner to it is y - x + (n - 1). Combining both, we can deduce (y, x)
    // for every node.
    let c1 = corners[0];
    let dist1 = bfs(&adj, c1);
    let c2 = corners
        .into_iter()
        .find(|&v| dist1[v] == n - 1)
        .context("input not a grid")?;
    let dist2 = bfs(&adj, c2);
    let coords: Vec<_> = zip(&dist1, &dist2)
        .map(|(&d1, &d2)| {
            let y = (d1 + d2 - (n - 1)) / 2;
            (y, d1 - y)
        })
        .collect();

    // Regardless of which corners we choose to base our coordinate system on,
    // the center is always at (n / 2, n / 2).
    let part1 = coords
        .iter()
        .position(|&c| c == (n / 2, n / 2))
        .context("broken input")?;
    let part1 = index_to_id(part1);

    // Use the three fixed positions in the target embedding coordinate system
    // to determine a mapping from our coordinate system to the target. It can
    // be described by the position of (0, 0) in the target coordinate system
    // (y0, x0), and a scale by which to scale distances of one in each axis.
    //
    // Assumptions made here:
    //
    // - every node position in the target coordinate system has integer
    //   coordinates.
    // - the three fixed points do not all lie on the same x or y coordinates.
    let first_three_coords = *coords.first_chunk().context("tiny input")?;
    let ((y0, x0), (y_scale, x_scale)) = determine_embedding(first_three_coords, fixed_positions)?;
    let (y, x) = coords[part2_index];
    let part2_y = y0 + y as i32 * y_scale;
    let part2_x = x0 + x as i32 * x_scale;
    let part2 = format!("{part2_y},{part2_x}");

    Ok((part1, part2))
}

fn determine_embedding(
    coords: [(usize, usize); 3],
    positions: [(i32, i32); 3],
) -> Result<((i32, i32), (i32, i32))> {
    let coords = coords.map(|(y, x)| (y as i32, x as i32));
    let y_scale = determine_scale(coords.map(|(y, _)| y), positions.map(|(y, _)| y), "y")?;
    let x_scale = determine_scale(coords.map(|(_, x)| x), positions.map(|(_, x)| x), "x")?;
    let y0 = positions[0].0 - coords[0].0 * y_scale;
    let x0 = positions[0].1 - coords[0].1 * x_scale;
    Ok(((y0, x0), (y_scale, x_scale)))
}

fn determine_scale(coords: [i32; 3], positions: [i32; 3], axis: &str) -> Result<i32> {
    let i = if coords[0] == coords[1] { 2 } else { 1 };
    let dxc = coords[i] - coords[0];
    let dxp = positions[i] - positions[0];
    ensure!(dxc != 0, "all fixed lights have the same {axis} coordinate");
    ensure!(dxp != 0, "fixed positions do not match input");
    ensure!(dxp % dxc == 0, "embedded coordinates are not integers");
    Ok(dxp / dxc)
}

fn bfs(adj: &[Neighbors], v0: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX; adj.len()];
    let mut queue = VecDeque::from_iter([v0]);
    dist[v0] = 0;
    while let Some(v) = queue.pop_front() {
        for &v2 in &adj[v] {
            if dist[v2] == usize::MAX {
                dist[v2] = dist[v] + 1;
                queue.push_back(v2);
            }
        }
    }

    dist
}

fn find_corners(adj: &[Neighbors]) -> Result<[usize; 4]> {
    adj.iter()
        .enumerate()
        .filter_map(|(v, neigh)| (neigh.len() == 2).then_some(v))
        .collect_array()
        .context("input is not a grid")
}

fn parse(input: &str, n: usize) -> Result<Vec<Neighbors>> {
    let mut adj = vec![ArrayVec::new(); n * n];
    for line in input.lines() {
        let (from, to) = line.split_once('-').context("missing - in line")?;
        let from = id_to_index(from)?;
        for to in to.split(',') {
            let to = id_to_index(to)?;
            adj[from].push(to);
            adj[to].push(from);
        }
    }
    Ok(adj)
}

fn id_to_index(id: &str) -> Result<usize> {
    // In the full inputs, node ids are [1..1680] + [2026]
    let id: usize = id.parse()?;
    let idx = if id == 2026 { 1680 } else { id - 1 };
    Ok(idx)
}

fn index_to_id(index: usize) -> usize {
    if index == 1680 { 2026 } else { index + 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test() {
        let (actual_part1, actual_part2) =
            solve(INPUT, 3, [(11, 20), (10, 22), (12, 20)], 6).unwrap();
        assert_eq!(actual_part1, 6);
        assert_eq!(actual_part2, "12,22");
    }
}
