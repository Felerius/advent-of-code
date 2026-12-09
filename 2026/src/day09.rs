use anyhow::{Result, bail};
use itertools::iproduct;
use ndarray::Array2;
use register::register;

use EdgeState::{Maybe, No, Yes};

type Pos = (usize, usize);

#[register]
fn run(input: &str) -> Result<(usize, usize)> {
    let height = input.lines().count();
    let width = input.len().div_ceil(height + 1);

    let mut state = State::new(height, width);
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.bytes().enumerate() {
            let states = match c {
                b'.' => continue,
                b'#' => [No, No, No, No],
                b'|' => [Yes, No, Yes, No],
                b'-' => [No, Yes, No, Yes],
                b'F' => [No, Yes, Yes, No],
                b'7' => [No, No, Yes, Yes],
                b'L' => [Yes, Yes, No, No],
                b'J' => [Yes, No, No, Yes],
                _ => bail!("invalid char in input: {}", char::from(c)),
            };
            state.set_around((y, x), states);
        }
    }

    let part1 = loop {
        if !cell_pass(&mut state) {
            break state.eval();
        }
    };

    let part2 = loop {
        let edges = edge_pass(&mut state);
        let cells = cell_pass(&mut state);
        if !edges && !cells {
            break state.eval();
        }
    };

    Ok((part1, part2))
}

fn cell_pass(state: &mut State) -> bool {
    let mut dirty = false;
    for cell in state.all_cells() {
        let states = state.around(cell);
        if states.map(|s| s != Maybe) == [true; 4] {
            continue;
        }

        let new_states = match states {
            [Yes, _, Yes, _] | [_, No, _, No] => [Yes, No, Yes, No],
            [_, Yes, _, Yes] | [No, _, No, _] => [No, Yes, No, Yes],
            [_, Yes, Yes, _] | [No, _, _, No] => [No, Yes, Yes, No],
            [_, _, Yes, Yes] | [No, No, _, _] => [No, No, Yes, Yes],
            [Yes, Yes, _, _] | [_, _, No, No] => [Yes, Yes, No, No],
            [Yes, _, _, Yes] | [_, No, No, _] => [Yes, No, No, Yes],
            _ => continue,
        };

        state.set_around(cell, new_states);
        dirty = true;
    }

    dirty
}

fn edge_pass(state: &mut State) -> bool {
    let mut dirty = false;

    for (edge, [cell1, cell2]) in state.all_inner_vert_edges() {
        if state.vert[edge] == Maybe && state.are_connected(cell1, cell2) {
            state.set_vert_edge(edge, No);
            dirty = true;
        }
    }

    for (edge, [cell1, cell2]) in state.all_inner_hor_edges() {
        if state.hor[edge] == Maybe && state.are_connected(cell1, cell2) {
            state.set_hor_edge(edge, No);
            dirty = true;
        }
    }

    dirty
}

struct State {
    height: usize,
    width: usize,
    vert: Array2<EdgeState>,
    hor: Array2<EdgeState>,
    dsu: Array2<(usize, usize)>,
}

impl State {
    fn new(height: usize, width: usize) -> Self {
        let vert = Array2::from_shape_fn((height + 1, width), |(y, _)| {
            if y == 0 || y == height { No } else { Maybe }
        });
        let hor = Array2::from_shape_fn((height, width + 1), |(_, x)| {
            if x == 0 || x == width { No } else { Maybe }
        });
        let dsu = Array2::from_shape_fn((height, width), |pos| pos);

        Self {
            height,
            width,
            vert,
            hor,
            dsu,
        }
    }

    fn all_cells(&self) -> impl Iterator<Item = Pos> + use<> {
        iproduct!(0..self.height, 0..self.width)
    }

    fn all_inner_vert_edges(&self) -> impl Iterator<Item = (Pos, [Pos; 2])> + use<> {
        iproduct!(0..self.height - 1, 0..self.width)
            .map(|(y, x)| ((y + 1, x), [(y, x), (y + 1, x)]))
    }

    fn all_inner_hor_edges(&self) -> impl Iterator<Item = (Pos, [Pos; 2])> + use<> {
        iproduct!(0..self.height, 0..self.width - 1)
            .map(|(y, x)| ((y, x + 1), [(y, x), (y, x + 1)]))
    }

    fn around(&self, (y, x): Pos) -> [EdgeState; 4] {
        let up = self.vert[(y, x)];
        let right = self.hor[(y, x + 1)];
        let down = self.vert[(y + 1, x)];
        let left = self.hor[(y, x)];
        [up, right, down, left]
    }

    fn set_around(&mut self, (y, x): Pos, [up, right, down, left]: [EdgeState; 4]) {
        self.set_vert_edge((y, x), up);
        self.set_hor_edge((y, x + 1), right);
        self.set_vert_edge((y + 1, x), down);
        self.set_hor_edge((y, x), left);
    }

    fn set_vert_edge(&mut self, (y, x): Pos, state: EdgeState) {
        self.vert[(y, x)] = state;
        if state == Yes {
            self.mark_connected((y, x), (y - 1, x));
        }
    }

    fn set_hor_edge(&mut self, (y, x): Pos, state: EdgeState) {
        self.hor[(y, x)] = state;
        if state == Yes {
            self.mark_connected((y, x), (y, x - 1));
        }
    }

    fn mark_connected(&mut self, cell1: Pos, cell2: Pos) {
        let pos1 = self.dsu_find(cell1);
        let pos2 = self.dsu_find(cell2);
        self.dsu[pos1] = pos2;
    }

    fn are_connected(&mut self, cell1: Pos, cell2: Pos) -> bool {
        self.dsu_find(cell1) == self.dsu_find(cell2)
    }

    fn dsu_find(&mut self, cell: Pos) -> Pos {
        if self.dsu[cell] != cell {
            self.dsu[cell] = self.dsu_find(self.dsu[cell]);
        }
        self.dsu[cell]
    }

    fn eval(&self) -> usize {
        self.all_cells()
            .map(|(y, x)| {
                let base = match self.around((y, x)) {
                    [Yes, No, Yes, No] => 2,
                    [No, Yes, No, Yes] => 3,
                    [No, Yes, Yes, No] => 5,
                    [No, No, Yes, Yes] => 7,
                    [Yes, Yes, No, No] => 11,
                    [Yes, No, No, Yes] => 13,
                    _ => 0,
                };
                (y + 1000 * x + 1) * base
            })
            .sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EdgeState {
    Yes,
    No,
    Maybe,
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY_INPUT: &str = "F-7\n|#|\nL-J";
    const INPUT: &str = "\
...#..
......
F...F.
L..7..
......
...#..";
    const LARGE_INPUT: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part1() {
        assert_eq!(run(TINY_INPUT).unwrap().0, 50104);
        assert_eq!(run(INPUT).unwrap().0, 290_521);
        assert_eq!(run(LARGE_INPUT).unwrap().0, 1_853_455);
    }

    #[test]
    fn test_part2() {
        assert_eq!(run(TINY_INPUT).unwrap().1, 50104);
        assert_eq!(run(INPUT).unwrap().1, 662_985);
        assert_eq!(run(LARGE_INPUT).unwrap().1, 2_663_193);
    }
}
