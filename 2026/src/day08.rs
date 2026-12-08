use anyhow::{Context, Result};
use itertools::Itertools;
use register::register;

#[register]
fn run(input: &str) -> Result<(String, String)> {
    let [l1, l2, l3] = input
        .lines()
        .collect_array()
        .context("expected three lines")?;
    let seed = l1.split_once(' ').context("invalid first line")?.1;
    let offset: usize = l2.rsplit_once(' ').context("invalid 2nd line")?.1.parse()?;
    let offset = offset - 1;
    let len: usize = l3.rsplit_once(' ').context("invalid 3rd line")?.1.parse()?;

    let offset2 = offset + 10_usize.pow(14);
    let part1 = make_string(seed, offset..offset + len)?;
    let part2 = make_string(seed, offset2..offset2 + len)?;
    Ok((part1, part2))
}

fn make_string(seed: &str, indices: impl IntoIterator<Item = usize>) -> Result<String> {
    let bytes = indices
        .into_iter()
        .map(|i| find_seed_index(i, seed.len()))
        .map(|i| seed.as_bytes()[i])
        .collect();
    String::from_utf8(bytes).context("input not ascii")
}

/// Repeatedly backtrack from an index in the final extended string to where
/// that character was copied from, until we arrive at the original character in
/// the seed string.
fn find_seed_index(mut i: usize, seed_len: usize) -> usize {
    while i >= seed_len {
        i -= seed_len;

        // j: offset of the block copied to the end that contains i
        // j: length of the last copied block that did _not_ contain i
        let j = ((8 * i + 1).isqrt() - 1) / 2;
        i -= j * (j + 1) / 2;
        i = 2 * j - i;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8";

    #[test]
    fn test() {
        let (p1, p2) = run(INPUT).unwrap();
        assert_eq!(p1, "dceacbed");
        assert_eq!(p2, "edebcaac");
    }
}
