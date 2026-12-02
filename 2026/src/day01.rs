use std::{cmp::Reverse, collections::HashMap};

use anyhow::Result;
use itertools::Itertools;
use register::register;
use utils::{
    hash::{FastBuildHasher, FastHashCollectionExt, FastHashMap},
    input::Input,
};

#[register]
fn run(input: &str) -> (usize, usize) {
    let mut counts = [0_u16; 1000];
    for num in input.unsigned_integers::<u16>() {
        counts[usize::from(num)] += 1;
    }

    let part1 = counts
        .into_iter()
        .enumerate()
        .k_smallest_by_key(3, |&(_, c)| Reverse(c))
        .map(|(k, _)| k)
        .product();
    let part2 = counts
        .into_iter()
        .enumerate()
        .filter(|&(_, c)| c > 0)
        .k_smallest_by_key(3, |&(_, c)| c)
        .map(|(k, _)| k)
        .product();

    (part1, part2)
}

#[register]
fn a_quick_select(input: &str) -> (u64, u64) {
    let counts: Vec<_> = input
        .unsigned_integers::<u16>()
        .counts_with_hasher(FastBuildHasher::default())
        .into_iter()
        .sorted_unstable_by_key(|&(_, c)| c)
        .collect();

    let part1 = counts
        .iter()
        .k_smallest_by_key(3, |&&(_, c)| Reverse(c))
        .map(|&(k, _)| u64::from(k))
        .product();
    let part2 = counts
        .iter()
        .k_smallest_by_key(3, |&&(_, c)| c)
        .map(|&(k, _)| u64::from(k))
        .product();

    (part1, part2)
}

#[register]
fn b_fast_io(input: &str) -> (u64, u64) {
    let counts: Vec<_> = input
        .unsigned_integers::<u16>()
        .counts_with_hasher(FastBuildHasher::default())
        .into_iter()
        .sorted_unstable_by_key(|&(_, c)| c)
        .collect();

    let part1 = counts
        .iter()
        .rev()
        .take(3)
        .map(|&(k, _)| u64::from(k))
        .product();
    let part2 = counts.iter().take(3).map(|&(k, _)| u64::from(k)).product();
    (part1, part2)
}

#[register]
fn c_fast_hashing(input: &str) -> Result<(u64, u64)> {
    let counts: Vec<_> = input
        .lines()
        .map(str::parse::<u16>)
        .try_fold(FastHashMap::<_, usize>::new(), |mut counts, num| {
            *counts.entry(num?).or_default() += 1;
            anyhow::Ok(counts)
        })?
        .into_iter()
        .sorted_unstable_by_key(|&(_, c)| c)
        .collect();

    let part1 = counts
        .iter()
        .rev()
        .take(3)
        .map(|&(k, _)| u64::from(k))
        .product();
    let part2 = counts.iter().take(3).map(|&(k, _)| u64::from(k)).product();
    Ok((part1, part2))
}

#[register]
fn d_basic(input: &str) -> Result<(u64, u64)> {
    let counts: Vec<_> = input
        .lines()
        .map(str::parse::<u16>)
        .try_fold(HashMap::<_, usize>::new(), |mut counts, num| {
            *counts.entry(num?).or_default() += 1;
            anyhow::Ok(counts)
        })?
        .into_iter()
        .sorted_unstable_by_key(|&(_, c)| c)
        .collect();

    let part1 = counts
        .iter()
        .rev()
        .take(3)
        .map(|&(k, _)| u64::from(k))
        .product();
    let part2 = counts.iter().take(3).map(|&(k, _)| u64::from(k)).product();
    Ok((part1, part2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test() {
        let expected = (186_276, 193_050);
        let expected_usize = (186_276, 193_050);
        assert_eq!(run(INPUT), expected_usize);
        assert_eq!(a_quick_select(INPUT), expected);
        assert_eq!(b_fast_io(INPUT), expected);
        assert_eq!(c_fast_hashing(INPUT).unwrap(), expected);
        assert_eq!(d_basic(INPUT).unwrap(), expected);
    }
}
