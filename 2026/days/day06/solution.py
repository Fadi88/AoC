"""Day 6."""

import functools
import math
import os
import time
from collections import defaultdict, deque


def timer(func):
    """Timer."""

    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        """Wrapper."""
        start = time.perf_counter()
        result = func(*args, **kwargs)
        end = time.perf_counter()
        print(f"[{func.__name__}] Result: {result}")
        duration = end - start
        time_units = {
            "ns": (1e-6, 1e9),
            "us": (1e-3, 1e6),
            "ms": (1, 1e3),
            "s": (float("inf"), 1),
        }
        for unit, (threshold, multiplier) in time_units.items():
            if duration < threshold:
                print(f"[{func.__name__}] Time: {duration * multiplier:.4f} {unit}")
                break
        return result

    return wrapper


def read_input(path: str | None = None) -> tuple[dict[int, set[int]], dict[int, int]]:
    """Read input."""
    path = path or os.path.join(os.path.dirname(__file__), "input.txt")
    graph: dict[int, set[int]] = defaultdict(set)
    degree: dict[int, int] = defaultdict(int)
    with open(path, "r", encoding="utf-8") as f:
        for line in f.read().strip().splitlines():
            node, rest = line.split("-")
            a = int(node)
            for other in rest.split(","):
                b = int(other)
                graph[a].add(b)
                graph[b].add(a)
                degree[a] += 1
                degree[b] += 1
    return graph, degree


def build_grid(graph: dict[int, set[int]]) -> list[list[int]]:
    """Build grid."""
    size = math.isqrt(len(graph))
    assert size * size == len(graph)
    corners = [n for n, adj in graph.items() if len(adj) == 2]
    dist_a = bfs(graph, corners[0])
    for c in corners:
        if dist_a[c] == size - 1:
            dist_b = bfs(graph, c)
            break

    grid = [[0] * size for _ in range(size)]
    for n in graph:
        da, db = dist_a[n], dist_b[n]
        grid[(da + db - size + 1) // 2][(da - db + size - 1) // 2] = n
    return grid


def bfs(graph: dict[int, set[int]], start: int) -> dict[int, int]:
    """BFS."""
    dist = {start: 0}
    queue = deque([start])
    while queue:
        cur = queue.popleft()
        for nxt in graph[cur]:
            if nxt not in dist:
                dist[nxt] = dist[cur] + 1
                queue.append(nxt)
    return dist


@timer
def part_1(graph: dict[int, set[int]], degree: dict[int, int]) -> int:
    """Part 1."""
    alive = set(graph)
    while len(alive) > 1:
        ring = {n for n in alive if degree[n] <= 3}
        alive -= ring
        for n in ring:
            for m in graph[n]:
                degree[m] -= 1
    return alive.pop()


def matmul(a: list[list[int]], b: list[list[int]]) -> list[list[int]]:
    """Matmul."""
    out = [[0] * len(b[0]) for _ in a]
    for i, row in enumerate(a):
        for k, b_row in enumerate(b):
            for j, val in enumerate(b_row):
                out[i][j] += row[k] * val
    return out


def sub(u: tuple[int, int], v: tuple[int, int]) -> tuple[int, int]:
    """u - v."""
    return u[0] - v[0], u[1] - v[1]


def add(u: tuple[int, int], v: tuple[int, int]) -> tuple[int, int]:
    """u + v."""
    return u[0] + v[0], u[1] + v[1]


def columns(u: tuple[int, int], v: tuple[int, int]) -> list[list[int]]:
    """[u | v]."""
    return [[u[0], v[0]], [u[1], v[1]]]


def apply(m: list[list[int]], v: tuple[int, int]) -> tuple[int, int]:
    """m @ v."""
    (x,), (y,) = matmul(m, [[v[0]], [v[1]]])
    return x, y


def right_divide(p: list[list[int]], q: list[list[int]]) -> list[list[int]]:
    """p @ inv(q)."""
    (a, b), (c, d) = q
    det = a * d - b * c
    adj = [[d, -b], [-c, a]]
    return [[v // det for v in row] for row in matmul(p, adj)]


@timer
def part_2(graph: dict[int, set[int]]) -> tuple[int, int]:
    """Part 2."""
    grid = build_grid(graph)
    pos = {n: (r, c) for r, row in enumerate(grid) for c, n in enumerate(row)}
    q1, q2, q3 = pos[1], pos[2], pos[3]
    p1, p2, p3 = (47, 30), (29, 59), (56, 35)

    # Q = [q2 - q1 | q3 - q1], P = [p2 - p1 | p3 - p1]
    q = columns(sub(q2, q1), sub(q3, q1))
    p = columns(sub(p2, p1), sub(p3, p1))
    # R = P @ inv(Q)
    rot = right_divide(p, q)
    # T = p1 - R @ q1
    trans = sub(p1, apply(rot, q1))
    # p = R @ q + T
    return add(apply(rot, pos[2026]), trans)


def main():
    """Main."""
    graph, degree = read_input()
    part_1(graph, degree)
    part_2(graph)


if __name__ == "__main__":
    main()
