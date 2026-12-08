use anyhow::{Context, Result};
#[allow(unused_imports)]
use itertools::Itertools;

/// Parse input.
pub fn parse(input: &str) -> Result<(&[u8], u64, u64)> {
    let mut values = input.lines().map(|line| line.split_once(": ").map(|(_, v)| v.trim()));
    let seed = values.next().flatten().context("missing seed")?;
    let start = values.next().flatten().context("missing start")?.parse()?;
    let length = values.next().flatten().context("missing length")?.parse()?;
    Ok((seed.as_bytes(), start, length))
}

/// Get letter.
fn letter(seed: &[u8], mut p: u64) -> u8 {
    let s = seed.len() as u64;
    while p >= s {
        let q = p - s;
        let k = ((8 * q + 1).isqrt() - 1) / 2;
        p = 2 * k - (q - k * (k + 1) / 2);
    }
    seed[p as usize]
}

/// Part 1.
pub fn part_1(input: &str) -> Result<String> {
    let (seed, start, length) = parse(input)?;
    let (start, length) = (start as usize, length as usize);
    let mut s = seed.to_vec();
    let mut n = 1;
    while s.len() < start + length - 1 {
        let block: Vec<u8> = s[n - 1..2 * n - 1].iter().rev().copied().collect();
        s.extend(block);
        n += 1;
    }
    Ok(String::from_utf8(s[start - 1..start - 1 + length].to_vec())?)
}

/// Part 2.
pub fn part_2(input: &str) -> Result<String> {
    // Every letter past the seed is a copy of an earlier one, so trace p back:
    // 1. After k steps the length is S + 1 + 2 + ... + k = S + k(k+1)/2.
    // 2. Let q = p - S. The last finished step is the largest k with k(k+1)/2 <= q.
    //    Solving k^2 + k - 2q <= 0 gives k = (isqrt(8q + 1) - 1) / 2.
    // 3. p sits in step k+1's block at offset = q - k(k+1)/2.
    // 4. Step k+1 copied positions k..2k reversed, so p came from 2k - offset.
    // 5. Repeat until p < S, then return seed[p].
    let (seed, start, length) = parse(input)?;
    let start = start + 100_000_000_000_000;
    let password: Vec<u8> = (start - 1..start - 1 + length).map(|p| letter(seed, p)).collect();
    Ok(String::from_utf8(password)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_example_1() {
        assert_eq!(part_1(EXAMPLE).unwrap(), "dceacbed");
    }

    #[test]
    fn test_example_2() {
        assert_eq!(part_2(EXAMPLE).unwrap(), "edebcaac");
    }

    #[test]
    fn test_part_1() {
        let result = part_1(&input()).unwrap();
        println!("Part 1 result: {}", result);
        assert_eq!(result, "swnsfqwnmbfqwrwn");
    }

    #[test]
    fn test_part_2() {
        let result = part_2(&input()).unwrap();
        println!("Part 2 result: {}", result);
        assert_eq!(result, "smbwqfsnrsmbfqnw");
    }
}
