use std::{cmp::Reverse, collections::BinaryHeap, mem};

use anyhow::{Context, Result};
use itertools::Itertools;
use ndarray::{Array2, ArrayView2, ShapeBuilder};
use register::register;

// Direction order: up, right, down, left
type Dists = [[usize; 4]; 4];

#[register]
fn run(input: &str) -> Result<(usize, usize)> {
    let (rooms, room_indices) = parse(input)?;

    let mut dists: Vec<_> = rooms
        .iter()
        .map(|room| {
            dijkstra(&room.mundane, |c| {
                if c == b'#' {
                    [[usize::MAX / 3; 4]; 4]
                } else {
                    [[1; 4]; 4]
                }
            })
        })
        .collect();
    let mut dists_next = dists.clone();
    for _ in 0..9 {
        for (dist, room) in dists_next.iter_mut().zip(&rooms) {
            *dist = dijkstra(&room.recursive, |c| dists[room_indices[usize::from(c)]]);
        }
        mem::swap(&mut dists, &mut dists_next);
    }

    let room_t = room_indices[usize::from(b'T')];
    Ok((dists[room_t][3][1] - 1, 0))
}

fn dijkstra(room: &ArrayView2<'_, u8>, inner_dists: impl Fn(u8) -> Dists) -> Dists {
    let (height, width) = room.dim();
    let entries = [
        (Side::TopOf, 0, width / 2),
        (Side::LeftOf, height / 2, width),
        (Side::TopOf, height, width / 2),
        (Side::LeftOf, height / 2, 0),
    ];

    let mut dists = [[usize::MAX / 3; 4]; 4];
    let mut heap = BinaryHeap::new();
    let mut best_top = Array2::zeros((height + 1, width));
    let mut best_left = Array2::zeros((height, width + 1));
    for (v0_idx, (side0, y0, x0)) in entries.into_iter().enumerate() {
        dists[v0_idx][v0_idx] = 0;
        heap.push((Reverse(0), side0, y0, x0));
        best_top.fill(usize::MAX / 3);
        best_left.fill(usize::MAX / 3);
        match side0 {
            Side::TopOf => best_top[(y0, x0)] = 0,
            Side::LeftOf => best_left[(y0, x0)] = 0,
        }

        while let Some((Reverse(dist), side, y, x)) = heap.pop() {
            let best_dist = match side {
                Side::TopOf => best_top[(y, x)],
                Side::LeftOf => best_left[(y, x)],
            };
            if dist > best_dist {
                continue;
            }

            if let Some(v1_idx) = entries.iter().position(|&e| e == (side, y, x)) {
                dists[v0_idx][v1_idx] = dist;
            }

            let neighbors1 = room.get((y, x)).map(|&f| {
                let dists = inner_dists(f);
                match side {
                    Side::TopOf => [
                        (Side::LeftOf, y, x + 1, dists[0][1]),
                        (Side::TopOf, y + 1, x, dists[0][2]),
                        (Side::LeftOf, y, x, dists[0][3]),
                    ],
                    Side::LeftOf => [
                        (Side::TopOf, y, x, dists[3][0]),
                        (Side::LeftOf, y, x + 1, dists[3][1]),
                        (Side::TopOf, y + 1, x, dists[3][2]),
                    ],
                }
            });

            let pos2 = match side {
                Side::TopOf => y.checked_sub(1).map(|y2| (y2, x)),
                Side::LeftOf => x.checked_sub(1).map(|x2| (y, x2)),
            };
            let neighbors2 = pos2.map(|(y2, x2)| {
                let dists2 = inner_dists(room[(y2, x2)]);
                match side {
                    Side::TopOf => [
                        (Side::TopOf, y2, x2, dists2[2][0]),
                        (Side::LeftOf, y2, x2 + 1, dists2[2][1]),
                        (Side::LeftOf, y2, x2, dists2[2][3]),
                    ],
                    Side::LeftOf => [
                        (Side::TopOf, y2, x2, dists2[1][0]),
                        (Side::TopOf, y2 + 1, x2, dists2[1][2]),
                        (Side::LeftOf, y2, x2, dists2[1][3]),
                    ],
                }
            });

            let neighbors = [neighbors1, neighbors2].into_iter().flatten().flatten();
            for (side2, y2, x2, d) in neighbors {
                let dist_entry = match side2 {
                    Side::TopOf => &mut best_top[(y2, x2)],
                    Side::LeftOf => &mut best_left[(y2, x2)],
                };
                if dist + d < *dist_entry {
                    *dist_entry = dist + d;
                    heap.push((Reverse(dist + d), side2, y2, x2));
                }
            }
        }
    }

    dists
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Side {
    TopOf,
    LeftOf,
}

fn parse(input: &str) -> Result<(Vec<Room<'_>>, [usize; 256])> {
    let mut room_indices = [usize::MAX; 256];
    let rooms = input
        .split("\n\n\n")
        .enumerate()
        .map(|(i, room_spec)| {
            let [name_line, recursive, mundane] = room_spec
                .split("\n\n")
                .collect_array()
                .context("invalid room spec")?;
            let room_label = name_line.as_bytes()[6];
            room_indices[usize::from(room_label)] = i;

            let height = recursive.lines().count();
            let width = recursive.len() / height;
            let shape = (height, width).strides((width + 1, 1));
            let recursive = ArrayView2::from_shape(shape, recursive.as_bytes())
                .context("invalid recursive spec")?;
            let mundane = ArrayView2::from_shape(shape, mundane.as_bytes())
                .context("invalid mundane spec")?;

            anyhow::Ok(Room { recursive, mundane })
        })
        .try_collect()?;

    Ok((rooms, room_indices))
}

#[derive(Debug, Clone, Copy)]
struct Room<'a> {
    recursive: ArrayView2<'a, u8>,
    mundane: ArrayView2<'a, u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    #[test]
    fn test() {
        assert_eq!(run(INPUT).unwrap().0, 19_472_200);
    }
}
