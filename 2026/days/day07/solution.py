"""
Advent of Code 2026 - Day 7
"""

import functools
import os
import re
import time
from fractions import Fraction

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


def parse(data: str) -> list:
    """Parse each line into (name, kind, args)."""
    rules = []
    for line in data.splitlines():
        if m := re.fullmatch(r"(\w+) is at (-?\d+),(-?\d+)", line):
            rules.append((m[1], "at", int(m[2]) + int(m[3]) * 1j))
        elif m := re.fullmatch(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)", line):
            rules.append((m[1], "from", (int(m[2]) + int(m[3]) * 1j, m[4])))
        elif m := re.fullmatch(r"(\w+) is between (\w+) and (\w+)", line):
            rules.append((m[1], "between", (m[2], m[3])))
    return rules


def fmt(z: complex) -> str:
    """Format a position as x,y."""
    return f"{z.real:g},{z.imag:g}"


@timer
def part_1(data: str) -> str:
    """Calculate the solution for Part 1."""
    rules = {name: (kind, args) for name, kind, args in parse(data)}

    @functools.cache
    def pos(name: str) -> complex:
        kind, args = rules[name]
        if kind == "at":
            return args
        if kind == "from":
            return pos(args[1]) + args[0]
        return (pos(args[0]) + pos(args[1])) / 2

    return fmt(pos("SHOVEL"))


@timer
def part_2(data: str) -> str:  # pylint: disable=too-many-locals
    """Calculate the solution for Part 2."""
    pivots = {}
    for name, kind, args in parse(data):
        row, c = {name: Fraction(1)}, [Fraction(0), Fraction(0)]
        if kind == "at":
            c = [Fraction(args.real), Fraction(args.imag)]
        elif kind == "from":
            row[args[1]] = row.get(args[1], 0) - 1
            c = [Fraction(args[0].real), Fraction(args[0].imag)]
        else:
            row[name] = Fraction(2)
            for parent in args:
                row[parent] = row.get(parent, 0) - 1
        for u in [u for u in row if u in pivots]:
            k = row.pop(u)
            rest, pc = pivots[u]
            for v, cv in rest.items():
                row[v] = row.get(v, 0) - k * cv
            c = [c[i] - k * pc[i] for i in (0, 1)]
        row = {u: cu for u, cu in row.items() if cu}
        if not row:
            continue
        p, k = next(iter(row.items()))
        rest = {u: cu / k for u, cu in row.items() if u != p}
        c = [ci / k for ci in c]
        for q, (qrest, qc) in pivots.items():
            if kq := qrest.pop(p, 0):
                for v, cv in rest.items():
                    qrest[v] = qrest.get(v, 0) - kq * cv
                pivots[q] = (qrest, [qc[i] - kq * c[i] for i in (0, 1)])
        pivots[p] = (rest, c)
    x, y = pivots["X"][1]
    return fmt(x + y * 1j)


def main():
    """Execute the solution for both parts."""
    input_data = read_input()
    part_1(input_data)
    part_2(input_data)


if __name__ == "__main__":
    main()
