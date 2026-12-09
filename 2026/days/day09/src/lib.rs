use anyhow::{bail, Result};
#[allow(unused_imports)]
use itertools::Itertools;

const SYMBOLS: &[u8; 6] = b"|-F7LJ";
const COST: [u64; 6] = [2, 3, 5, 7, 11, 13];
const CONN: [u8; 6] = [0b1010, 0b0101, 0b0011, 0b0110, 0b1001, 0b1100];
const WALL: u8 = 1 << 6;
const OPEN: u8 = 0b11_1111;

/// Board.
pub struct Board {
    w: usize,
    h: usize,
    cells: usize,
    dirs: [(i64, i64); 4],
    fits: [[u8; 4]; 6],
}

/// Turn by i.
fn turn((x, y): (i64, i64)) -> (i64, i64) {
    (-y, x)
}

/// Parse input.
pub fn parse(input: &str) -> Result<(Board, Vec<u8>)> {
    let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let (h, w) = (rows.len(), rows.first().map_or(0, |r| r.len()));
    let mut dom = Vec::with_capacity(w * h);
    for &ch in rows.iter().flat_map(|r| r.iter()) {
        dom.push(match ch {
            b'.' => OPEN,
            b'#' => WALL,
            _ => match SYMBOLS.iter().position(|&s| s == ch) {
                Some(s) => 1 << s,
                None => bail!("bad tile {}", ch as char),
            },
        });
    }
    let mut dirs = [(1, 0); 4];
    for k in 1..4 {
        dirs[k] = turn(dirs[k - 1]);
    }
    let conn = |t: usize| if t == 6 { 0 } else { CONN[t] };
    let mut fits = [[0; 4]; 6];
    for (s, row) in fits.iter_mut().enumerate() {
        for (k, f) in row.iter_mut().enumerate() {
            *f = (0..7)
                .filter(|&t| (CONN[s] >> k & 1) == (conn(t) >> ((k + 2) % 4) & 1))
                .fold(0, |m, t| m | 1 << t);
        }
    }
    let cells = dom.iter().filter(|&&m| m != WALL).count();
    Ok((Board { w, h, cells, dirs, fits }, dom))
}

impl Board {
    /// Step.
    fn step(&self, i: usize, k: usize) -> Option<usize> {
        let (x, y) = ((i % self.w) as i64 + self.dirs[k].0, (i / self.w) as i64 + self.dirs[k].1);
        (0..self.w as i64).contains(&x).then_some(())?;
        (0..self.h as i64).contains(&y).then_some(())?;
        Some(y as usize * self.w + x as usize)
    }

    /// Neighbours.
    fn around(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        (0..4).filter_map(move |k| self.step(i, k))
    }

    /// Fixed connections.
    fn fixed(m: u8) -> u8 {
        (0..6).filter(|s| m >> s & 1 == 1).fold(0xF, |a, s| a & CONN[s])
    }

    /// Fill shapes.
    fn fill(&self, mut dom: Vec<u8>, mut todo: Vec<usize>, looped: bool) -> Option<Vec<u8>> {
        loop {
            while let Some(p) = todo.pop() {
                if dom[p] == WALL {
                    continue;
                }
                let keep = (0..6)
                    .filter(|&s| dom[p] >> s & 1 == 1)
                    .filter(|&s| {
                        (0..4).all(|k| {
                            self.fits[s][k] & self.step(p, k).map_or(WALL, |q| dom[q]) != 0
                        })
                    })
                    .fold(0, |m, s| m | 1 << s);
                if keep == 0 {
                    return None;
                }
                if keep != dom[p] {
                    dom[p] = keep;
                    todo.extend(self.around(p));
                }
            }
            if !looped {
                return Some(dom);
            }
            let fixed: Vec<u8> = dom
                .iter()
                .map(|&m| if m == WALL { 0 } else { Self::fixed(m) })
                .collect();
            let mut seen = vec![false; dom.len()];
            for a in 0..dom.len() {
                if fixed[a].count_ones() != 1 || seen[a] {
                    continue;
                }
                let (mut prev, mut b, mut len) = (a, self.step(a, fixed[a].trailing_zeros() as usize)?, 2);
                seen[a] = true;
                while fixed[b].count_ones() == 2 {
                    seen[b] = true;
                    let next = (0..4)
                        .filter(|k| fixed[b] >> k & 1 == 1)
                        .filter_map(|k| self.step(b, k))
                        .find(|&q| q != prev)?;
                    (prev, b, len) = (b, next, len + 1);
                }
                seen[b] = true;
                if len < 3 || len >= self.cells {
                    continue;
                }
                if let Some(k) = (0..4).find(|&k| self.step(a, k) == Some(b)) {
                    for (c, d) in [(a, k), (b, (k + 2) % 4)] {
                        dom[c] &= !(0..6).filter(|s| CONN[*s] >> d & 1 == 1).fold(0, |m, s| m | 1 << s);
                        todo.push(c);
                        todo.extend(self.around(c));
                    }
                }
            }
            if let Some(r) = (0..dom.len()).find(|&i| fixed[i].count_ones() == 2 && !seen[i]) {
                let (mut prev, mut b, mut len) = (r, self.step(r, fixed[r].trailing_zeros() as usize)?, 1);
                while b != r {
                    let next = (0..4)
                        .filter(|k| fixed[b] >> k & 1 == 1)
                        .filter_map(|k| self.step(b, k))
                        .find(|&q| q != prev)?;
                    (prev, b, len) = (b, next, len + 1);
                }
                if len != self.cells {
                    return None;
                }
            }
            if todo.is_empty() {
                break;
            }
        }
        let Some(p) = (0..dom.len())
            .filter(|&i| dom[i] != WALL && dom[i].count_ones() > 1)
            .min_by_key(|&i| dom[i].count_ones())
        else {
            return Some(dom);
        };
        (0..6).filter(|s| dom[p] >> s & 1 == 1).find_map(|s| {
            let mut next = dom.clone();
            next[p] = 1 << s;
            self.fill(next, std::iter::once(p).chain(self.around(p)).collect(), true)
        })
    }

    /// Print time.
    fn total(&self, dom: &[u8]) -> u64 {
        dom.iter()
            .enumerate()
            .filter(|(_, &m)| m != WALL && m.count_ones() == 1)
            .map(|(i, &m)| COST[m.trailing_zeros() as usize] * (1 + (i / self.w) as u64 + 1000 * (i % self.w) as u64))
            .sum()
    }
}

/// Solve puzzle.
fn solve(input: &str, looped: bool) -> Result<u64> {
    let (board, dom) = parse(input)?;
    let todo = (0..dom.len()).collect();
    match board.fill(dom, todo, looped) {
        Some(dom) => Ok(board.total(&dom)),
        None => bail!("no solution"),
    }
}

/// Part 1.
pub fn part_1(input: &str) -> Result<String> {
    Ok(solve(input, false)?.to_string())
}

/// Part 2.
pub fn part_2(input: &str) -> Result<String> {
    Ok(solve(input, true)?.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    const EXAMPLE_1: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const EXAMPLE_2: &str = "F-7
|#|
L-J";

    const EXAMPLE_3: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_example_1() {
        assert_eq!(part_1(EXAMPLE_1).unwrap(), "290521");
        assert_eq!(part_1(EXAMPLE_2).unwrap(), "50104");
        assert_eq!(part_1(EXAMPLE_3).unwrap(), "1853455");
    }

    #[test]
    fn test_example_2() {
        assert_eq!(part_2(EXAMPLE_1).unwrap(), "662985");
        assert_eq!(part_2(EXAMPLE_3).unwrap(), "2663193");
    }

    #[test]
    fn test_part_1() {
        let result = part_1(&input()).unwrap();
        println!("Part 1 result: {}", result);
        assert_eq!(result, "7917554176");
    }

    #[test]
    fn test_part_2() {
        let result = part_2(&input()).unwrap();
        println!("Part 2 result: {}", result);
        assert_eq!(result, "8650695882");
    }
}
