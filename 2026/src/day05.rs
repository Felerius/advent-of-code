use std::{collections::VecDeque, str::FromStr};

use anyhow::{Context, Result, bail};
use itertools::Itertools;
use register::register;

#[register]
fn run(input: &str) -> Result<(usize, usize)> {
    let buttons: Vec<Button> = input
        .split_ascii_whitespace()
        .map(str::parse)
        .try_collect()?;

    let mut seen = [false; 10_000];
    let mut queue = VecDeque::with_capacity(10_000);
    queue.extend([0, u32::MAX]);
    seen[0] = true;

    let mut part1 = 0;
    let mut presses = 0;
    while let Some(num) = queue.pop_front() {
        if num == u32::MAX {
            presses += 1;
            if presses == 3 {
                part1 = sum_seen(&seen);
            }

            if queue.is_empty() {
                break;
            }
            queue.push_back(u32::MAX);
            continue;
        }

        for &button in &buttons {
            let num2 = button.apply(num);
            if num2 < 10_000 && !seen[num2 as usize] {
                seen[num2 as usize] = true;
                queue.push_back(num2);
            }
        }
    }

    let part2 = sum_seen(&seen);
    Ok((part1, part2))
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn apply(self, num: u32) -> u32 {
        match self {
            Self::Append(d) => 10 * num + u32::from(d),
            Self::Multiply(d) => num * u32::from(d),
            Self::Divide(d) => num / u32::from(d),
            Self::Replace(from, to) => replace_digits(num, from, to),
            Self::Octal => to_octal(num),
            Self::Backspace => num / 10,
        }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s
            .strip_circumfix('[', ']')
            .context("button definition not wrapped in []")?;
        let button = match *s.as_bytes() {
            [d] if d.is_ascii_digit() => Self::Append(d - b'0'),
            [b'*', d] if d.is_ascii_digit() => Self::Multiply(d - b'0'),
            [b'/', d] if d.is_ascii_digit() => Self::Divide(d - b'0'),
            [d1, b'-', b'>', d2] if d1.is_ascii_digit() && d2.is_ascii_digit() => {
                Self::Replace(d1 - b'0', d2 - b'0')
            }
            [b'o', b'c', b't'] => Self::Octal,
            [b'b', b'k', b's', b'p'] => Self::Backspace,
            _ => bail!("invalid button definition: {s}"),
        };
        Ok(button)
    }
}

fn replace_digits(mut num: u32, from: u8, to: u8) -> u32 {
    let from = u32::from(from);
    let to = u32::from(to);
    if num == 0 && from == 0 {
        return to;
    }

    let mut pow10 = 1;
    let mut res = 0;
    while num != 0 {
        let d = num % 10;
        let d2 = if d == from { to } else { d };
        res += pow10 * d2;
        pow10 *= 10;
        num /= 10;
    }
    res
}

fn to_octal(mut num: u32) -> u32 {
    let mut pow10 = 1;
    let mut res = 0;
    while num != 0 {
        res += pow10 * (num % 8);
        pow10 *= 10;
        num /= 8;
    }
    res
}

fn sum_seen(seen: &[bool]) -> usize {
    seen.iter()
        .enumerate()
        .filter_map(|(i, &b)| b.then_some(i))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        assert_eq!(
            run("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap(),
            (4268, 35_332_647)
        );
    }
}
