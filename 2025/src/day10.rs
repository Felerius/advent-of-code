use anyhow::{Context, Result};
use arrayvec::ArrayVec;
use itertools::Itertools;
use register::register;
use utils::num::bits;
use z3::{Optimize, SatResult, ast::Int};

#[register]
fn run(input: &str) -> Result<(u32, usize)> {
    let mut part1 = 0;
    let mut part2 = 0;
    for line in input.lines() {
        let (wanted, tail) = line.split_once(' ').context("invalid input")?;
        let (buttons, joltages) = tail.rsplit_once(' ').context("invalid input")?;
        let wanted = parse_bitset(wanted);
        let buttons: Vec<_> = buttons
            .split_ascii_whitespace()
            .map(parse_bitset_from_nums)
            .try_collect()?;
        let joltages = parse_joltages(joltages)?;

        let mut min = u32::MAX;
        for set in 0_u32..1 << buttons.len() {
            let active = bits(set).fold(0, |acc, i| acc ^ buttons[i]);
            if active == wanted {
                min = min.min(set.count_ones());
            }
        }
        part1 += min;

        let z3 = Optimize::new();
        let vars: Vec<_> = buttons
            .iter()
            .map(|_| Int::fresh_const(""))
            .inspect(|var| z3.assert(&var.ge(0)))
            .collect();
        let objective = vars.iter().cloned().reduce(|a, b| &a + &b).unwrap();
        z3.minimize(&objective);
        for (i, &j) in joltages.iter().enumerate() {
            let sum = buttons
                .iter()
                .zip(&vars)
                .filter(|&(&button, _)| button & (1 << i) != 0)
                .map(|(_, var)| var.clone())
                .reduce(|a, b| &a + &b)
                .unwrap();
            z3.assert(&sum.eq(j));
        }
        let result = z3.check(&[]);
        assert_eq!(result, SatResult::Sat);
        part2 += z3
            .get_model()
            .unwrap()
            .eval(&objective, true)
            .unwrap()
            .as_u64()
            .unwrap() as usize;
        // let mut best = usize::MAX;
        // solve(&mut joltages, &mut best, 0, &buttons);
        // part2 += dbg!(best);
    }

    Ok((part1, part2))
}

fn parse_bitset(s: &str) -> u16 {
    s.bytes()
        .rev()
        .skip(1)
        .take(s.len() - 2)
        .fold(0_u16, |bs, b| (bs << 1) | u16::from(b == b'#'))
}

fn parse_bitset_from_nums(s: &str) -> Result<u16> {
    s[1..s.len() - 1].split(',').try_fold(0_u16, |bs, num_str| {
        let num: u8 = num_str.parse().context("invalid number")?;
        Ok(bs | (1 << num))
    })
}

fn parse_joltages(s: &str) -> Result<ArrayVec<u8, 10>> {
    s[1..s.len() - 1]
        .split(',')
        .map(|num_str| num_str.parse().context("invalid number"))
        .try_collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

    #[test]
    fn test() {
        assert_eq!(run(INPUT).unwrap(), (7, 33));
    }
}
