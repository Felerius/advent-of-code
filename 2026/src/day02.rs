use anyhow::{Context, Result};
use itertools::Itertools;
use register::register;

const CYCLE: &[u8] = b"roygbv";
const MOD: usize = CYCLE.len();

#[register]
fn run(input: &str) -> Result<(usize, usize)> {
    let (_, part1, mut counts) = parse(input).try_fold(
        (0, 0, [0_usize; MOD]),
        |(pos, part1, mut counts), target| {
            let target = target?;
            counts[target] += 1;
            anyhow::Ok((target, part1 + dist(pos, target), counts))
        },
    )?;

    counts[0] += 1;
    let repetitions: usize = counts.iter().map(|&c| c.saturating_sub(1)).sum();
    let jumps: usize = [0, 5, 4, 3, 2, 1]
        .into_iter()
        .filter(|&i| counts[i] > 0)
        .array_windows()
        .map(|[i, j]| dist(i, j))
        .sum();
    let part2 = 6 * repetitions + jumps;

    Ok((part1, part2))
}

fn parse(input: &str) -> impl Iterator<Item = Result<usize>> {
    input.bytes().map(|b| {
        CYCLE
            .iter()
            .position(|&b2| b == b2)
            .with_context(|| format!("invalid char in input: {}", char::from(b)))
    })
}

fn dist(from: usize, to: usize) -> usize {
    if from == to {
        MOD
    } else {
        (to + MOD - from) % MOD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(run("obbvb").unwrap().0, 16);
        assert_eq!(run("roygbv").unwrap().0, 11);
        assert_eq!(run("vbgyor").unwrap().0, 30);
        assert_eq!(run("vvvvvv").unwrap().0, 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(run("rybryb").unwrap().1, 32);
        assert_eq!(run("vrvbvg").unwrap().1, 33);
        assert_eq!(run("groovyyoyo").unwrap().1, 55);
        assert_eq!(run("roygbvroygbvroygbv").unwrap().1, 103);
    }
}
