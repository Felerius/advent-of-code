use register::register;

#[register]
fn run(input: &str) -> (usize, usize) {
    let part1 = input.lines().map(shortest_cycle_with_wildcards).sum();
    let concat: Vec<u8> = input.lines().flat_map(|l| l.bytes()).collect();
    let part2 = shortest_cycle_with_wildcards(&concat);
    (part1, part2)
}

fn shortest_cycle_with_wildcards(s: impl AsRef<[u8]>) -> usize {
    let s = s.as_ref();
    let n = s.len();
    let mut fixed = Vec::with_capacity(n);
    (1..n)
        .find(|&m| {
            fixed.clear();
            fixed.resize(m, None);
            s.iter().enumerate().all(|(i, &c)| {
                fixed[i % m] = match (c, fixed[i % m]) {
                    (b'?', existing) => existing,
                    (c, None) => Some(c),
                    (c, Some(c2)) if c == c2 => Some(c),
                    _ => return false,
                };
                true
            })
        })
        .unwrap_or(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_cycle_with_wildcards() {
        assert_eq!(shortest_cycle_with_wildcards("rgbrgbrgbr"), 3);
        assert_eq!(shortest_cycle_with_wildcards("?rv"), 2);
        assert_eq!(shortest_cycle_with_wildcards("o??v???y"), 5);
        assert_eq!(shortest_cycle_with_wildcards("??bg?v??"), 4);
        assert_eq!(shortest_cycle_with_wildcards("??b?????"), 1);
        assert_eq!(shortest_cycle_with_wildcards("???"), 1);
    }
}
