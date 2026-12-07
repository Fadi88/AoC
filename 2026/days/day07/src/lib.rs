use anyhow::{bail, Context, Result};
#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::HashMap;
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

/// Exact rational number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frac {
    num: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

impl Frac {
    const ZERO: Frac = Frac { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Frac {
        let g = gcd(num, den) * den.signum();
        Frac {
            num: num / g,
            den: den / g,
        }
    }

    fn int(n: i64) -> Frac {
        Frac::new(n as i128, 1)
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }
}

impl Add for Frac {
    type Output = Frac;
    fn add(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den + o.num * self.den, self.den * o.den)
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den - o.num * self.den, self.den * o.den)
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.num * o.num, self.den * o.den)
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den, self.den * o.num)
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

type Point = [Frac; 2];

/// A location rule.
#[derive(Clone, Copy, Debug)]
pub enum Rule<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

fn point(s: &str) -> Result<Point> {
    let (x, y) = s.split_once(',').context("bad point")?;
    Ok([Frac::int(x.parse()?), Frac::int(y.parse()?)])
}

/// Parse each line into (name, rule).
pub fn parse(input: &str) -> Result<Vec<(&str, Rule<'_>)>> {
    input
        .lines()
        .map(|line| {
            let t: Vec<&str> = line.split_whitespace().collect();
            let rule = match t.as_slice() {
                [_, "is", "at", p] => Rule::At(point(p)?),
                [_, "is", "between", a, "and", b] => Rule::Between(a, b),
                [_, "is", d, "from", base] => Rule::From(point(d)?, base),
                _ => bail!("bad line: {line}"),
            };
            Ok((t[0], rule))
        })
        .collect()
}

fn fmt(p: Point) -> String {
    format!("{},{}", p[0], p[1])
}

fn pos<'a>(
    name: &'a str,
    rules: &HashMap<&'a str, Rule<'a>>,
    cache: &mut HashMap<&'a str, Point>,
) -> Point {
    if let Some(&p) = cache.get(name) {
        return p;
    }
    let p = match rules[name] {
        Rule::At(p) => p,
        Rule::From(d, base) => {
            let b = pos(base, rules, cache);
            [b[0] + d[0], b[1] + d[1]]
        }
        Rule::Between(a, b) => {
            let (a, b) = (pos(a, rules, cache), pos(b, rules, cache));
            let two = Frac::int(2);
            [(a[0] + b[0]) / two, (a[1] + b[1]) / two]
        }
    };
    cache.insert(name, p);
    p
}

/// Part 1.
pub fn part_1(input: &str) -> Result<String> {
    let rules: HashMap<_, _> = parse(input)?.into_iter().collect();
    Ok(fmt(pos("SHOVEL", &rules, &mut HashMap::new())))
}

type Row<'a> = HashMap<&'a str, Frac>;

fn sub<'a>(row: &mut Row<'a>, name: &'a str, v: Frac) {
    let e = row.entry(name).or_insert(Frac::ZERO);
    *e = *e - v;
}

/// Part 2.
pub fn part_2(input: &str) -> Result<String> {
    let one = Frac::int(1);
    let mut pivots: HashMap<&str, (Row, Point)> = HashMap::new();
    for (name, rule) in parse(input)? {
        let mut row = Row::from([(name, one)]);
        let mut c = [Frac::ZERO; 2];
        match rule {
            Rule::At(p) => c = p,
            Rule::From(d, base) => {
                sub(&mut row, base, one);
                c = d;
            }
            Rule::Between(a, b) => {
                row.insert(name, Frac::int(2));
                sub(&mut row, a, one);
                sub(&mut row, b, one);
            }
        }
        let known: Vec<&str> = row.keys().copied().filter(|u| pivots.contains_key(u)).collect();
        for u in known {
            let k = row.remove(u).unwrap();
            let (rest, pc) = &pivots[u];
            for (&v, &cv) in rest {
                sub(&mut row, v, k * cv);
            }
            c = [c[0] - k * pc[0], c[1] - k * pc[1]];
        }
        row.retain(|_, cu| !cu.is_zero());
        let Some((&p, &k)) = row.iter().next() else {
            continue;
        };
        let rest: Row = row
            .iter()
            .filter(|(&u, _)| u != p)
            .map(|(&u, &cu)| (u, cu / k))
            .collect();
        let c = [c[0] / k, c[1] / k];
        for (qrest, qc) in pivots.values_mut() {
            if let Some(kq) = qrest.remove(p) {
                for (&v, &cv) in &rest {
                    sub(qrest, v, kq * cv);
                }
                *qc = [qc[0] - kq * c[0], qc[1] - kq * c[1]];
            }
        }
        pivots.insert(p, (rest, c));
    }
    Ok(fmt(pivots["X"].1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_example_1() {
        assert_eq!(part_1(EXAMPLE).unwrap(), "10185,13797");
    }

    #[test]
    fn test_part_1() {
        let result = part_1(&input()).unwrap();
        println!("Part 1 result: {}", result);
        assert_eq!(result, "17517,15487");
    }

    #[test]
    fn test_part_2() {
        let result = part_2(&input()).unwrap();
        println!("Part 2 result: {}", result);
        assert_eq!(result, "15699,13150");
    }
}
