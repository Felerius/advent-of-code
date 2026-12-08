use std::ops::Range;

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

    let indices: Vec<_> = [offset, offset + 10_usize.pow(14)]
        .into_iter()
        .flat_map(|o| (0..len).map(move |i| o + i))
        .map(|i| to_copy_source(i, seed.len()))
        .collect();
    let max_idx = indices.iter().copied().max().unwrap_or_default();

    let s = extend_to_include(seed, max_idx);
    let make_string = |r: Range<usize>| {
        String::from_utf8(indices[r].iter().map(|&i| s[i]).collect()).expect("asciiness got lost")
    };
    Ok((make_string(0..len), make_string(len..2 * len)))
}

fn extend_to_include(seed: &str, i: usize) -> Vec<u8> {
    let mut s = seed.as_bytes().to_vec();
    for j in 0.. {
        if s.len() >= i {
            break;
        }
        let start = s.len();
        s.extend_from_within(j..=2 * j);
        s[start..].reverse();
    }
    s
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
