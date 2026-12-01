use anyhow::Result;
use itertools::Itertools;

pub fn parse(input: &str) -> Result<Vec<u16>> {
    Ok(input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?)
}

/// IDs sorted by how often they appear, most common first.
fn by_count(input: &str) -> Result<Vec<u16>> {
    let counts = parse(input)?.into_iter().counts();
    Ok(counts
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .map(|(id, _)| id)
        .collect())
}

pub fn part_1(input: &str) -> Result<String> {
    let ids = by_count(input)?;
    Ok(ids[..3].iter().map(|&id| u64::from(id)).product::<u64>().to_string())
}

pub fn part_2(input: &str) -> Result<String> {
    let ids = by_count(input)?;
    Ok(ids[ids.len() - 3..].iter().map(|&id| u64::from(id)).product::<u64>().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76";

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE).unwrap(), "186276");
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(EXAMPLE).unwrap(), "193050");
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&input()).unwrap(), "108962172");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&input()).unwrap(), "7919340");
    }
}
