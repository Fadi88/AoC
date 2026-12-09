"""
Advent of Code 2026 - Day 9
"""

import functools
import os
import time

# pylint: disable=fixme


def timer(func):
    """Decorator to measure the execution time of a function."""

    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        """Wrapper function to execute the decorated function and print its runtime."""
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


def read_input() -> str:
    """Read and parse the input file."""
    input_path = os.path.join(os.path.dirname(__file__), "input.txt")
    with open(input_path, "r", encoding="utf-8") as f:
        return f.read().strip()


SHAPES = {
    "|": (2, {-1j, 1j}),
    "-": (3, {-1, 1}),
    "F": (5, {1j, 1}),
    "7": (7, {1j, -1}),
    "L": (11, {-1j, 1}),
    "J": (13, {-1j, -1}),
}
DIRS = [1j**k for k in range(4)]
CONN = {s: ds for s, (_, ds) in SHAPES.items()} | {"#": set()}
FITS = {
    s: {d: {t for t in CONN if (d in CONN[s]) == (-d in CONN[t])} for d in DIRS}
    for s in SHAPES
}


def fill(dom: dict, todo: list, loop: bool) -> dict | None:
    """Fill shapes."""
    dom = {p: set(v) for p, v in dom.items()}
    while todo:
        p = todo.pop()
        keep = {
            s
            for s in dom[p]
            if not [d for d in DIRS if not FITS[s][d] & dom.get(p + d, {"#"})]
        }
        if not keep:
            return None
        if keep != dom[p]:
            dom[p] = keep
            todo.extend([p + d for d in DIRS if p + d in dom])
        if todo or not loop:
            continue
        adj = {
            q: [q + d for d in DIRS if not [s for s in dom[q] if d not in CONN[s]]]
            for q in dom
        }
        seen = set()
        for a in dom:
            if len(adj[a]) != 1 or a in seen:
                continue
            prev, b, path = a, adj[a][0], {a}
            while len(adj[b]) == 2:
                path.add(b)
                prev, b = b, [q for q in adj[b] if q != prev][0]
            seen |= path | {b}
            if b - a in DIRS and len(path) + 1 < len(dom):
                dom[a] = {s for s in dom[a] if b - a not in CONN[s]}
                dom[b] = {s for s in dom[b] if a - b not in CONN[s]}
                todo.extend([q + d for q in (a, b) for d in DIRS if q + d in dom])
        ring = [q for q in dom if len(adj[q]) == 2 and q not in seen]
        if ring:
            prev, b, size = ring[0], adj[ring[0]][0], 1
            while b != ring[0]:
                prev, b, size = b, [q for q in adj[b] if q != prev][0], size + 1
            if size != len(dom):
                return None
    if not loop:
        return dom
    open_cells = [p for p in dom if len(dom[p]) > 1]
    if not open_cells:
        return dom
    p = min(open_cells, key=lambda q: len(dom[q]))
    for s in sorted(dom[p]):
        if res := fill(dom | {p: {s}}, [p] + [p + d for d in DIRS if p + d in dom], loop):
            return res
    return None


def solve(data: str, loop: bool) -> int:
    """Solve puzzle."""
    dom = {
        complex(c, r): set(SHAPES) if ch == "." else {ch}
        for r, row in enumerate(data.splitlines())
        for c, ch in enumerate(row)
        if ch != "#"
    }
    dom = fill(dom, list(dom), loop)
    return sum(
        [
            SHAPES[min(v)][0] * (1 + int(p.imag) + 1000 * int(p.real))
            for p, v in dom.items()
            if len(v) == 1
        ]
    )


@timer
def part_1(data: str) -> int:
    """Calculate the solution for Part 1."""
    return solve(data, False)


@timer
def part_2(data: str) -> int:
    """Calculate the solution for Part 2."""
    return solve(data, True)


def main():
    """Execute the solution for both parts."""
    input_data = read_input()
    part_1(input_data)
    part_2(input_data)


if __name__ == "__main__":
    main()
