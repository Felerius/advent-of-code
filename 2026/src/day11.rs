use std::ops::Range;

use anyhow::{Context, Result, bail};
use register::register;

#[register]
fn run(input: &str) -> Result<(i64, i64)> {
    let input = parse(input)?;
    let part1 = input.iter().fold(2026, |acc, &(instr, cond)| {
        let skip = if cond.greater {
            acc <= cond.comp
        } else {
            acc >= cond.comp
        };
        match instr {
            _ if skip => acc,
            Instruction::Add(val) => acc + val,
            Instruction::ValMinus(val) => val - acc,
        }
    });

    #[expect(clippy::single_range_in_vec_init)]
    let mut ranges = vec![2026..2027];
    let mut ranges_tmp = Vec::new();
    for &(instr, cond) in input.iter().rev() {
        for Range { start: l, end: r } in ranges.drain(..) {
            let (l2, r2) = match instr {
                Instruction::Add(val) => (l - val, r - val),
                Instruction::ValMinus(val) => (val - r + 1, val - l + 1),
            };

            // Assume condition doesn't match
            let (l, r) = if cond.greater {
                (l, r.min(cond.comp + 1))
            } else {
                (l.max(cond.comp), r)
            };

            // Assume condition does match
            let (l2, r2) = if cond.greater {
                (l2.max(cond.comp + 1), r2)
            } else {
                (l2, r2.min(cond.comp))
            };

            ranges_tmp.extend([l..r, l2..r2]);
        }

        ranges_tmp.retain(|r| r.start < r.end);
        ranges_tmp.sort_unstable_by_key(|r| r.start);
        for range in ranges_tmp.drain(..) {
            if let Some(last) = ranges.last_mut()
                && range.start <= last.end
            {
                last.end = last.end.max(range.end);
            } else {
                ranges.push(range);
            }
        }
    }

    let part2 = ranges
        .into_iter()
        .map(|range| range.end - range.start)
        .sum();

    Ok((part1, part2))
}

fn parse(input: &str) -> Result<Vec<(Instruction, Condition)>> {
    input
        .lines()
        .map(|line| {
            let (main, cond) = if let Some((main, cond)) = line.split_once(" if acc ") {
                let (op, comp) = cond.split_once(' ').context("invalid input")?;
                let cond = Condition {
                    greater: op == ">",
                    comp: comp.parse()?,
                };
                (main, cond)
            } else {
                let no_op = Condition {
                    greater: false,
                    comp: i64::MAX,
                };
                (line, no_op)
            };

            let instr = if let Some(val) = main.strip_prefix("acc = acc + ") {
                Instruction::Add(val.parse()?)
            } else if let Some(val) = main.strip_circumfix("acc = ", " - acc") {
                Instruction::ValMinus(val.parse()?)
            } else {
                bail!("could not parse instruction: {main}");
            };

            Ok((instr, cond))
        })
        .collect()
}

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Add(i64),
    ValMinus(i64),
}

#[derive(Debug, Clone, Copy)]
struct Condition {
    greater: bool,
    comp: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test() {
        assert_eq!(run(INPUT).unwrap(), (3545, 40));
    }
}
