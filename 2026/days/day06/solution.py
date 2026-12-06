"""Day 6."""

import functools
import os
import time
import math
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


def read_input(path: str | None = None) -> dict[int, set[int]]:
    """Read input."""
    path = path or os.path.join(os.path.dirname(__file__), "input.txt")
    graph: dict[int, set[int]] = defaultdict(set)
    with open(path, "r", encoding="utf-8") as f:
        for line in f.read().strip().splitlines():
            node, rest = line.split("-")
            for other in rest.split(","):
                graph[int(node)].add(int(other))
                graph[int(other)].add(int(node))
    return graph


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
def part_1(graph: dict[int, set[int]]) -> int:
    """Part 1."""
    degree = {n: len(adj) for n, adj in graph.items()}
    layer = [n for n in graph if degree[n] < 4]
    seen = set(layer)
    while len(layer) > 1:
        next_layer = []
        for n in layer:
            for m in graph[n]:
                degree[m] -= 1
                if m not in seen and degree[m] < 4:
                    seen.add(m)
                    next_layer.append(m)
        layer = next_layer
    return layer[0]


def matmul(a: list[list[int]], b: list[list[int]]) -> list[list[int]]:
    """Matmul."""
    out = [[0] * len(b[0]) for _ in a]
    for i in range(len(a)):
        for j in range(len(b[0])):
            for k in range(len(b)):
                out[i][j] += a[i][k] * b[k][j]
    return out


@timer
def part_2(graph: dict[int, set[int]]) -> tuple[int, int]:
    """Part 2."""
    grid = build_grid(graph)
    pos = {n: (r, c) for r, row in enumerate(grid) for c, n in enumerate(row)}

    # p = R @ q + T
    (r1, c1), (r2, c2), (r3, c3) = pos[1], pos[2], pos[3]
    (x1, y1), (x2, y2), (x3, y3) = (47, 30), (29, 59), (56, 35)
    # adj(Q), Q = [q2 - q1 | q3 - q1]
    q_adj = [[c3 - c1, -(r3 - r1)], [-(c2 - c1), r2 - r1]]
    # det(Q)
    det = (r2 - r1) * (c3 - c1) - (r3 - r1) * (c2 - c1)
    # P = [p2 - p1 | p3 - p1]
    p = [[x2 - x1, x3 - x1], [y2 - y1, y3 - y1]]
    # R = P @ adj(Q) / det(Q)
    rot = [[v // det for v in row] for row in matmul(p, q_adj)]
    # T = p1 - R @ q1
    (a,), (b,) = matmul(rot, [[r1], [c1]])
    trans = (x1 - a, y1 - b)

    # p = R @ q + T
    (x,), (y,) = matmul(rot, [[pos[2026][0]], [pos[2026][1]]])
    return x + trans[0], y + trans[1]


def main():
    """Main."""
    graph = read_input()
    part_1(graph)
    part_2(graph)


if __name__ == "__main__":
    main()
