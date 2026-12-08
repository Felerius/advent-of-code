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
        .map(|i| backtrack(i, seed.len()))
        .map(|i| seed.as_bytes()[i])
        .collect();
    String::from_utf8(bytes).context("input not ascii")
}

fn backtrack(mut i: usize, seed_len: usize) -> usize {
    while i >= seed_len {
        i = to_copy_source(i, seed_len);
    }
    i
}

fn to_copy_source(mut i: usize, seed_len: usize) -> usize {
    if i < seed_len {
        return i;
    }

    i -= seed_len;
    (1..)
        .find_map(|w| {
            if i < w {
                Some(2 * w - 2 - i)
            } else {
                i -= w;
                None
            }
        })
        .expect("infinite loop finished")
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
