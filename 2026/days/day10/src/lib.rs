use anyhow::Result;
#[allow(unused_imports)]
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// Region.
pub struct Region {
    open: Vec<bool>,
    moves: [isize; 4],
    robots: Vec<usize>,
    shelters: Vec<usize>,
}

/// Parse input.
pub fn parse(input: &str) -> Vec<Region> {
    let mut regions = Vec::new();
    for block in input.trim().split("\n\n") {
        let w = block.lines().next().map_or(0, str::len) as isize;
        let (mut open, mut robots, mut shelters) = (Vec::new(), Vec::new(), Vec::new());
        for (i, ch) in block.lines().flat_map(str::bytes).enumerate() {
            open.push(ch != b'#');
            match ch {
                b'@' => robots.push(i),
                b'S' => shelters.push(i),
                _ => {}
            }
        }
        regions.push(Region {
            open,
            moves: [1, -1, w, -w],
            robots,
            shelters,
        });
    }
    regions
}

impl Region {
    /// Step.
    fn step(&self, p: usize, d: isize) -> usize {
        let q = p.wrapping_add_signed(d);
        if self.open.get(q) == Some(&true) {
            q
        } else {
            p
        }
    }

    /// Bfs.
    fn bfs(&self, starts: &[usize]) -> Vec<u32> {
        let mut dist = vec![u32::MAX; self.open.len()];
        let mut queue = VecDeque::new();
        for &s in starts {
            dist[s] = 0;
            queue.push_back(s);
        }
        while let Some(p) = queue.pop_front() {
            for &d in &self.moves {
                let q = self.step(p, d);
                if dist[q] == u32::MAX {
                    dist[q] = dist[p] + 1;
                    queue.push_back(q);
                }
            }
        }
        dist
    }
}

pub fn part_1(input: &str) -> Result<String> {
    let mut total = 1u64;
    for region in parse(input) {
        let n = region.shelters.len();
        let mut best = vec![u64::MAX; 1 << n];
        best[0] = 0;
        for &robot in &region.robots {
            let seen = region.bfs(&[robot]);
            let mut nxt = vec![u64::MAX; 1 << n];
            for (taken, &cost) in best.iter().enumerate().filter(|(_, &c)| c != u64::MAX) {
                for (j, &s) in region.shelters.iter().enumerate() {
                    if taken >> j & 1 == 0 && seen[s] != u32::MAX {
                        let key = taken | 1 << j;
                        nxt[key] = nxt[key].min(cost + seen[s] as u64);
                    }
                }
            }
            best = nxt;
        }
        total *= best.into_iter().min().unwrap_or(0);
    }
    Ok(total.to_string())
}

pub fn part_2(input: &str) -> Result<String> {
    let mut total = 1u64;
    for region in parse(input) {
        let dist = region.bfs(&region.shelters);
        let h = |state: &[usize]| state.iter().map(|&p| dist[p]).max().unwrap_or(0);
        let start = region.robots.clone();
        let mut seen = HashMap::from([(start.clone(), 0)]);
        let mut heap = BinaryHeap::from([Reverse((h(&start), 0, start))]);
        while let Some(Reverse((f, g, state))) = heap.pop() {
            if f == g {
                total *= g as u64;
                break;
            }
            if g > seen[&state] {
                continue;
            }
            for &d in &region.moves {
                let nxt: Vec<usize> = state.iter().map(|&p| region.step(p, d)).collect();
                if seen.get(&nxt).is_none_or(|&s| s > g + 1) {
                    seen.insert(nxt.clone(), g + 1);
                    heap.push(Reverse((g + 1 + h(&nxt), g + 1, nxt)));
                }
            }
        }
    }
    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    #[test]
    fn test_part_1() {
        let result = part_1(&input()).unwrap();
        println!("Part 1 result: {}", result);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_part_2() {
        let result = part_2(&input()).unwrap();
        println!("Part 2 result: {}", result);
        assert!(!result.is_empty());
    }
}
