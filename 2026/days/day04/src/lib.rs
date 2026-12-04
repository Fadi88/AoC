use anyhow::Result;
use itertools::Itertools;

fn min_period(barcode: &[u8]) -> usize {
    (1..barcode.len())
        .find(|&p| {
            (0..p).all(|k| {
                barcode[k..]
                    .iter()
                    .step_by(p)
                    .filter(|&&c| c != b'?')
                    .all_equal()
            })
        })
        .unwrap_or(barcode.len())
}

pub fn part_1(input: &str) -> Result<String> {
    let total: usize = input
        .split_whitespace()
        .map(|line| min_period(line.as_bytes()))
        .sum();
    Ok(total.to_string())
}

pub fn part_2(input: &str) -> Result<String> {
    let barcode: Vec<u8> = input.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    Ok(min_period(&barcode).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }


    #[test]
    fn test_part_1_example() {
        let example = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(part_1(example).unwrap(), "16");
    }

    #[test]
    fn test_part_2_example() {
        let example = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(part_2(example).unwrap(), "16");
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&input()).unwrap(), "7993");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&input()).unwrap(), "1709");
    }
}
