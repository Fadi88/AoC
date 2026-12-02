use anyhow::{anyhow, Result};

const COLORS: &[u8; 6] = b"roygbv";

/// Program as color indices (0 = red .. 5 = violet).
pub fn parse(input: &str) -> Result<Vec<usize>> {
    input
        .trim()
        .bytes()
        .map(|ch| {
            COLORS
                .iter()
                .position(|&c| c == ch)
                .ok_or_else(|| anyhow!("unknown color {:?}", ch as char))
        })
        .collect()
}

pub fn part_1(input: &str) -> Result<String> {
    let mut cc = 0;
    let mut s = 0u64;
    for nc in parse(input)? {
        let delta = (nc + 6 - cc) % 6;
        s += if delta != 0 { delta } else { 6 } as u64;
        cc = nc;
    }
    Ok(s.to_string())
}

pub fn part_2(input: &str) -> Result<String> {
    let data = parse(input)?;
    let moves: [[(usize, usize); 6]; 6] =
        std::array::from_fn(|cc| std::array::from_fn(|i| (6 - i, (cc + 6 - i) % 6)));
    let mut counts = [0u64; 6];
    for &ch in &data {
        counts[ch] += 1;
    }
    let mut cc = 0;
    let mut s = 0u64;
    for _ in &data {
        for &(delta, nc) in &moves[cc] {
            if counts[nc] > 0 {
                counts[nc] -= 1;
                s += delta as u64;
                cc = nc;
                break;
            }
        }
    }
    Ok(s.to_string())
}

pub fn part_2_max(input: &str) -> Result<String> {
    let data = parse(input)?;
    let k = data.iter().map(|&ch| (6 - ch) % 6).max().unwrap_or(0);
    Ok((6 * data.len() - k).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    #[test]
    fn test_part_1_examples() {
        for (prog, expected) in [("obbvb", "16"), ("roygbv", "11"), ("vbgyor", "30"), ("vvvvvv", "35")] {
            assert_eq!(part_1(prog).unwrap(), expected, "{prog}");
        }
    }

    #[test]
    fn test_part_2_examples() {
        for (prog, expected) in [
            ("rybryb", "32"),
            ("vrvbvg", "33"),
            ("groovyyoyo", "55"),
            ("roygbvroygbvroygbv", "103"),
        ] {
            assert_eq!(part_2(prog).unwrap(), expected, "{prog}");
            assert_eq!(part_2_max(prog).unwrap(), expected, "{prog}");
        }
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&input()).unwrap(), "3743");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&input()).unwrap(), "6241");
        assert_eq!(part_2_max(&input()).unwrap(), "6241");
    }
}
