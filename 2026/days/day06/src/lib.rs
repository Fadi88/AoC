use anyhow::Result;
#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};

type Graph = HashMap<i64, HashSet<i64>>;
type Vec2 = (i64, i64);
type Mat = [[i64; 2]; 2];

/// Parse.
pub fn parse(input: &str) -> Graph {
    let mut graph = Graph::new();
    for line in input.lines() {
        let (node, rest) = line.split_once('-').unwrap();
        let a: i64 = node.parse().unwrap();
        for other in rest.split(',') {
            let b: i64 = other.parse().unwrap();
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }
    graph
}

/// BFS.
fn bfs(graph: &Graph, start: i64) -> HashMap<i64, i64> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(cur) = queue.pop_front() {
        for &nxt in &graph[&cur] {
            if !dist.contains_key(&nxt) {
                dist.insert(nxt, dist[&cur] + 1);
                queue.push_back(nxt);
            }
        }
    }
    dist
}

/// Build grid.
fn build_grid(graph: &Graph) -> Vec<Vec<i64>> {
    let size = (graph.len() as f64).sqrt() as i64;
    assert_eq!(size * size, graph.len() as i64);
    let corners: Vec<i64> = graph
        .iter()
        .filter(|(_, adj)| adj.len() == 2)
        .map(|(&n, _)| n)
        .collect();
    let dist_a = bfs(graph, corners[0]);
    let mut dist_b = HashMap::new();
    for c in &corners {
        if dist_a[c] == size - 1 {
            dist_b = bfs(graph, *c);
            break;
        }
    }

    let mut grid = vec![vec![0; size as usize]; size as usize];
    for &n in graph.keys() {
        let (da, db) = (dist_a[&n], dist_b[&n]);
        grid[((da + db - size + 1) / 2) as usize][((da - db + size - 1) / 2) as usize] = n;
    }
    grid
}

/// Part 1.
pub fn part_1(input: &str) -> Result<String> {
    let graph = parse(input);
    let mut degree: HashMap<i64, usize> = graph.iter().map(|(&n, adj)| (n, adj.len())).collect();
    let mut layer: Vec<i64> = graph.keys().copied().filter(|n| degree[n] < 4).collect();
    let mut seen: HashSet<i64> = layer.iter().copied().collect();
    while layer.len() > 1 {
        let mut next_layer = Vec::new();
        for n in &layer {
            for m in &graph[n] {
                let d = degree.get_mut(m).unwrap();
                *d -= 1;
                if *d < 4 && seen.insert(*m) {
                    next_layer.push(*m);
                }
            }
        }
        layer = next_layer;
    }
    Ok(layer[0].to_string())
}

/// Matmul.
fn matmul(a: Mat, b: Mat) -> Mat {
    let mut out = [[0; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                out[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    out
}

/// u - v.
fn sub(u: Vec2, v: Vec2) -> Vec2 {
    (u.0 - v.0, u.1 - v.1)
}

/// u + v.
fn add(u: Vec2, v: Vec2) -> Vec2 {
    (u.0 + v.0, u.1 + v.1)
}

/// [u | v].
fn columns(u: Vec2, v: Vec2) -> Mat {
    [[u.0, v.0], [u.1, v.1]]
}

/// m @ v.
fn apply(m: Mat, v: Vec2) -> Vec2 {
    (m[0][0] * v.0 + m[0][1] * v.1, m[1][0] * v.0 + m[1][1] * v.1)
}

/// p @ inv(q).
fn right_divide(p: Mat, q: Mat) -> Mat {
    let [[a, b], [c, d]] = q;
    let det = a * d - b * c;
    let adj = [[d, -b], [-c, a]];
    matmul(p, adj).map(|row| row.map(|v| v / det))
}

/// Part 2.
pub fn part_2(input: &str) -> Result<String> {
    let grid = build_grid(&parse(input));
    let mut pos: HashMap<i64, Vec2> = HashMap::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &n) in row.iter().enumerate() {
            pos.insert(n, (r as i64, c as i64));
        }
    }
    let (q1, q2, q3) = (pos[&1], pos[&2], pos[&3]);
    let (p1, p2, p3) = ((47, 30), (29, 59), (56, 35));

    // Q = [q2 - q1 | q3 - q1], P = [p2 - p1 | p3 - p1]
    let q = columns(sub(q2, q1), sub(q3, q1));
    let p = columns(sub(p2, p1), sub(p3, p1));
    // R = P @ inv(Q)
    let rot = right_divide(p, q);
    // T = p1 - R @ q1
    let trans = sub(p1, apply(rot, q1));
    // p = R @ q + T
    let (x, y) = add(apply(rot, pos[&2026]), trans);
    Ok(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    fn input() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
    }

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(EXAMPLE).unwrap(), "6");
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&input()).unwrap(), "1500");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&input()).unwrap(), "27,44");
    }
}
