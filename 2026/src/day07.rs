use anyhow::{Context, Result, bail, ensure};
use register::register;
use z3::{Solver, ast::Real};

#[register]
fn run(input: &str) -> Result<(String, String)> {
    let solver = Solver::new();
    for line in input.lines() {
        let err = || format!("could not parse instruction: {line}");
        let (node, rest) = line.split_once(" is ").with_context(err)?;
        let (node_x, node_y) = vars(node);
        if let Some(rest) = rest.strip_prefix("at ") {
            let (x, y) = parse_pos(rest).with_context(err)?;
            solver.assert(node_x.eq(x));
            solver.assert(node_y.eq(y));
        } else if let Some((pos, other)) = rest.split_once(" from ") {
            let (dx, dy) = parse_pos(pos).with_context(err)?;
            let (other_x, other_y) = vars(other);
            solver.assert((node_x - other_x).eq(dx));
            solver.assert((node_y - other_y).eq(dy));
        } else if let Some(rest) = rest.strip_prefix("between ")
            && let Some((left, right)) = rest.split_once(" and ")
        {
            let (left_x, left_y) = vars(left);
            let (right_x, right_y) = vars(right);
            solver.assert((&node_x - left_x).eq(right_x - node_x));
            solver.assert((&node_y - left_y).eq(right_y - node_y));
        } else {
            bail!(err())
        }
    }

    let ((shovel_x, shovel_y), (x_x, x_y)) = solver
        .check_and_get_model((vars("SHOVEL"), vars("X")), true)
        .context("not solvable")?;
    let part1 = format!("{},{}", check_int(&shovel_x)?, check_int(&shovel_y)?);
    let part2 = format!("{},{}", check_int(&x_x)?, check_int(&x_y)?);
    Ok((part1, part2))
}

fn check_int(var: &Real) -> Result<i64> {
    let (num, den) = var
        .as_rational()
        .context("as_rational returned None, whatever that means")?;
    ensure!(den == 1, "solver variable is not an int");
    Ok(num)
}

fn vars(label: &str) -> (Real, Real) {
    let x = Real::new_const(format!("{label}_x"));
    let y = Real::new_const(format!("{label}_y"));
    (x, y)
}

fn parse_pos(s: &str) -> Result<(Real, Real)> {
    let (x, y) = s
        .split_once(',')
        .context("expected coordinate separated by ','")?;
    let x = x.parse().context("expected x coordinate")?;
    let y = y.parse().context("expected y coordinate")?;
    Ok((Real::from_rational(x, 1), Real::from_rational(y, 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Changed from website to include an X value
    const INPUT: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
X is at 0,0";

    #[test]
    fn test() {
        assert_eq!(run(INPUT).unwrap().0, "10185,13797");
    }
}
