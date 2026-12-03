use std::collections::{HashMap, HashSet};

use anyhow::Result;
use itertools::iproduct;

type Point = (i32, i32);

pub fn parse(input: &str) -> HashSet<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(x, line)| {
            line.bytes()
                .enumerate()
                .filter(|&(_, ch)| ch == b'#')
                .map(move |(y, _)| (x as i32, y as i32))
        })
        .collect()
}

pub fn part_1(input: &str) -> Result<String> {
    let trees = parse(input);
    let mut rows: HashMap<i32, Vec<i32>> = HashMap::new();
    for &(x, y) in &trees {
        rows.entry(x).or_default().push(y);
    }

    let total: usize = rows
        .iter()
        .map(|(&x, cols)| {
            iproduct!(cols, cols)
                .filter(|&(&left, &right)| {
                    let bottom = x + right - left;
                    left < right
                        && trees.contains(&(bottom, left))
                        && trees.contains(&(bottom, right))
                })
                .count()
        })
        .sum();
    Ok(total.to_string())
}

pub fn part_2(input: &str) -> Result<String> {
    let trees = parse(input);
    let total = iproduct!(&trees, &trees)
        .filter(|&(&(x1, y1), &(x2, y2))| {
            let (dx, dy) = (x2 - x1, y2 - y1);
            dx >= 0
                && dy > 0
                && trees.contains(&(x1 + dy, y1 - dx))
                && trees.contains(&(x2 + dy, y2 - dx))
        })
        .count();
    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    #[test]
    fn test_part_1_examples() {
        for (map, expected) in [
            ("#...#\n.....\n.....\n.....\n#...#", "1"),
            (".#..#\n.....\n.....\n.#..#\n.....", "1"),
            (".....\n.....\n.##..\n.##..\n.....", "1"),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", "1"),
            ("#..#\n.##.\n.##.\n#..#", "2"),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", "2"),
            ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", "2"),
            (".##..\n.##.#\n.....\n#.##.\n..##.", "2"),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", "5"),
            ("#####\n#####\n#####\n#####\n#####", "30"),
        ] {
            assert_eq!(part_1(map).unwrap(), expected, "\n{map}");
        }
    }

    #[test]
    fn test_part_2_examples() {
        for (map, expected) in [
            ("#...#\n.....\n.....\n.....\n#...#", "1"),
            (".#...\n....#\n.....\n#....\n...#.", "1"),
            ("..#..\n.....\n#...#\n.....\n..#..", "1"),
            ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", "1"),
            ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", "6"),
            ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", "6"),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", "5"),
            ("#######\n#######\n#######\n#######\n#######\n#######\n#######", "196"),
        ] {
            assert_eq!(part_2(map).unwrap(), expected, "\n{map}");
        }
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&input()).unwrap(), "418");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&input()).unwrap(), "2544");
    }
}
