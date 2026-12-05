use anyhow::Result;
#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::HashSet;

pub fn parse(input: &str) -> Vec<&str> {
    input
        .split_whitespace()
        .map(|b| b.trim_start_matches('[').trim_end_matches(']'))
        .collect()
}

fn press(v: u64, b: &str) -> u64 {
    let s = v.to_string();
    let num = |t: &str| t.parse::<u64>().unwrap_or(0);
    if b == "oct" {
        return num(&format!("{v:o}"));
    }
    if b == "bksp" {
        return num(&s[..s.len() - 1]);
    }
    if let Some(a) = b.strip_prefix('*') {
        return v * num(a);
    }
    if let Some(a) = b.strip_prefix('/') {
        return v / num(a);
    }
    if let Some((x, y)) = b.split_once("->") {
        return num(&s.replace(x, y));
    }
    num(&(s + b))
}

/// BFS
fn reach(btns: &[&str], mut steps: usize, limit: u64) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut new = HashSet::from([0]);
    while !new.is_empty() && steps > 0 {
        steps -= 1;
        let mut nxt = HashSet::new();
        for &v in &new {
            for b in btns {
                let n = press(v, b);
                if n <= limit && !seen.contains(&n) {
                    seen.insert(n);
                    nxt.insert(n);
                }
            }
        }
        new = nxt;
    }
    seen
}

pub fn part_1(input: &str) -> Result<String> {
    let btns = parse(input);
    Ok(reach(&btns, 3, u64::MAX).iter().sum::<u64>().to_string())
}

pub fn part_2(input: &str) -> Result<String> {
    let btns = parse(input);
    Ok(reach(&btns, usize::MAX, 9999).iter().sum::<u64>().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE).unwrap(), "4268");
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(EXAMPLE).unwrap(), "35332647");
    }

    #[test]
    fn test_part_1() {
        let result = part_1(&input()).unwrap();
        println!("Part 1 result: {}", result);
        assert_eq!(result, "18957");
    }

    #[test]
    fn test_part_2() {
        let result = part_2(&input()).unwrap();
        println!("Part 2 result: {}", result);
        assert_eq!(result, "40767683");
    }
}
