use anyhow::{Context, Result};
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

    let mut pos = 0;
    let mut part2 = 0;
    for _ in 0..input.len() {
        let (dist, target) = (1..=MOD)
            .rev()
            .map(|d| (d, (pos + d) % MOD))
            .find(|&(_, target)| counts[target] > 0)
            .expect("logic error: should still be at least one instruction left");
        counts[target] -= 1;
        part2 += dist;
        pos = target;
    }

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
