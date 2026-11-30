use anyhow::{Context, Result};
use register::register;
use utils::hash::{FastHashCollectionExt, FastHashMap};

#[register]
fn run<'a>(input: &'a str) -> Result<(usize, usize)> {
    let mut nodes = FastHashMap::new();
    let mut node_index = |name: &'a str| {
        let next = nodes.len();
        *nodes.entry(name).or_insert(next)
    };
    let mut adj = Vec::new();
    for line in input.lines() {
        let (from, edges) = line.split_once(": ").context("invalid input")?;
        let from = node_index(from);
        if adj.len() <= from {
            adj.resize(from + 1, Vec::new());
        }
        adj[from] = edges.split(' ').map(&mut node_index).collect();
    }
    let [you, svr, dac, fft, out] = ["you", "svr", "dac", "fft", "out"].map(&mut node_index);
    adj.resize(nodes.len(), Vec::new());
    let graph = Graph {
        adj,
        you,
        out,
        svr,
        dac,
        fft,
    };

    let part1 = count_paths(graph.you, &graph, &mut vec![None; nodes.len()]);
    let part2 = count_paths2(graph.svr, 0, &graph, &mut vec![[None; 3]; nodes.len()]);

    Ok((part1, part2))
}

fn count_paths(node: usize, graph: &Graph, dp: &mut [Option<usize>]) -> usize {
    if node == graph.out {
        1
    } else if let Some(ans) = dp[node] {
        ans
    } else {
        let ans = graph.adj[node]
            .iter()
            .map(|&next| count_paths(next, graph, dp))
            .sum();
        dp[node] = Some(ans);
        ans
    }
}

fn count_paths2(node: usize, mut seen: u8, graph: &Graph, dp: &mut [[Option<usize>; 3]]) -> usize {
    seen += u8::from(node == graph.dac) + u8::from(node == graph.fft);
    if node == graph.out {
        usize::from(seen == 2)
    } else if let Some(ans) = dp[node][usize::from(seen)] {
        ans
    } else {
        let ans = graph.adj[node]
            .iter()
            .map(|&next| count_paths2(next, seen, graph, dp))
            .sum();
        dp[node][usize::from(seen)] = Some(ans);
        ans
    }
}

struct Graph {
    adj: Vec<Vec<usize>>,
    you: usize,
    out: usize,
    svr: usize,
    dac: usize,
    fft: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "\
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";

    const INPUT2: &str = "\
svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";

    #[test]
    fn part1() {
        assert_eq!(run(INPUT1).unwrap().0, 5);
    }

    #[test]
    fn part2() {
        assert_eq!(run(INPUT2).unwrap().1, 2);
    }
}
