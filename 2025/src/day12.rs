use anyhow::{Context, Result};
use itertools::Itertools;
use register::register;

#[register]
fn run(input: &str) -> Result<(usize, usize)> {
    let mut lines = input.lines();
    let blocked: Vec<_> = lines
        .by_ref()
        .tuples()
        .take(6)
        .map(|(_, l1, l2, l3, _)| {
            [l1, l2, l3]
                .iter()
                .flat_map(|l| l.bytes())
                .filter(|&b| b == b'#')
                .count()
        })
        .collect();

    let mut part1 = 0;
    for line in lines {
        let (size, counts) = line.split_once(": ").context("invalid input")?;
        let (width, height) = size.split_once('x').context("invalid size")?;
        let width: usize = width.parse()?;
        let height: usize = height.parse()?;
        let counts: Vec<_> = counts
            .split_ascii_whitespace()
            .map(str::parse::<usize>)
            .try_collect()?;

        let fitting_lower_bound = (width / 3) * (height / 3);
        let total_patterns: usize = counts.iter().sum();
        let total_blocked: usize = counts.iter().zip(&blocked).map(|(c, b)| c * b).sum();
        assert!(
            total_patterns <= fitting_lower_bound || width * height < total_blocked,
            "inputs are nice and obvious"
        );

        part1 += usize::from(total_patterns <= fitting_lower_bound);
    }

    Ok((part1, 0))
}
