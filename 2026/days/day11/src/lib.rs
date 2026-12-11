use anyhow::Result;
#[allow(unused_imports)]
use itertools::Itertools;

const BOUND: i128 = 1_000_000_000_000_000_000_000_000_000_000;

/// Instruction.
pub struct Instr {
    add: bool,
    x: i128,
    cond: u8,
    y: i128,
}

/// Parse input.
pub fn parse(input: &str) -> Vec<Instr> {
    let mut program = Vec::new();
    for line in input.trim().lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let add = parts[2] == "acc";
        let x = (if add { parts[4] } else { parts[2] }).parse().unwrap();
        let (cond, y) = if parts.len() > 5 {
            (parts[7].as_bytes()[0], parts[8].parse().unwrap())
        } else {
            (b' ', 0)
        };
        program.push(Instr { add, x, cond, y });
    }
    program
}

fn merge_ranges(mut ranges: Vec<(i128, i128)>) -> Vec<(i128, i128)> {
    ranges.sort_unstable();
    let mut merged: Vec<(i128, i128)> = Vec::with_capacity(ranges.len());
    for (a, b) in ranges {
        match merged.last_mut() {
            Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    merged
}

pub fn part_1(input: &str) -> Result<String> {
    let program = parse(input);
    let mut acc: i128 = 2026;
    for ins in &program {
        if (ins.cond == b'<' && acc >= ins.y) || (ins.cond == b'>' && acc <= ins.y) {
            continue;
        }
        acc = if ins.add { acc + ins.x } else { ins.x - acc };
    }
    Ok(acc.to_string())
}

pub fn part_2(input: &str) -> Result<String> {
    let program = parse(input);
    let mut ranges = vec![(2026_i128, 2026_i128)];
    for ins in program.iter().rev() {
        let (lo_c, hi_c) = match ins.cond {
            b'<' => (-BOUND, ins.y - 1),
            b'>' => (ins.y + 1, BOUND),
            _ => (-BOUND, BOUND),
        };
        let mut found = Vec::with_capacity(ranges.len() * 2);
        for &(a, b) in &ranges {
            let (pa, pb) = if ins.add {
                (a - ins.x, b - ins.x)
            } else {
                (ins.x - b, ins.x - a)
            };
            if pa.max(lo_c) <= pb.min(hi_c) {
                found.push((pa.max(lo_c), pb.min(hi_c)));
            }
            if ins.cond == b'<' && a.max(ins.y) <= b {
                found.push((a.max(ins.y), b));
            }
            if ins.cond == b'>' && a <= b.min(ins.y) {
                found.push((a, b.min(ins.y)));
            }
        }
        ranges = merge_ranges(found);
    }
    Ok(ranges
        .iter()
        .map(|&(a, b)| b - a + 1)
        .sum::<i128>()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    #[test]
    fn test_example() {
        assert_eq!(part_1(EXAMPLE).unwrap(), "3545");
        assert_eq!(part_2(EXAMPLE).unwrap(), "40");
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
