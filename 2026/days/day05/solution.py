"""
Advent of Code 2026 - Day 5
"""

import functools
import math
import os
import re
import time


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


def read_input() -> list[str]:
    """Read and parse the input file."""
    input_path = os.path.join(os.path.dirname(__file__), "input.txt")
    with open(input_path, "r", encoding="utf-8") as f:
        return re.findall(r"\[([^\]]+)\]", f.read())


def press(v: int, b: str) -> int:
    """Apply one operation to a value."""
    s = str(v)
    if b == "oct":
        return int(f"{v:o}")
    if b == "bksp":
        return int(s[:-1] or 0)
    if b[0] == "*":
        return v * int(b[1:])
    if b[0] == "/":
        return v // int(b[1:])
    if "->" in b:
        return int(s.replace(*b.split("->")))
    return int(s + b)


def reach(btns: list[str], steps=math.inf, limit=math.inf) -> set[int]:
    """BFS"""
    seen, new = {0}, {0}
    while new and steps > 0:
        steps -= 1
        nxt = set()
        for v in new:
            for b in btns:
                n = press(v, b)
                if n <= limit and n not in seen:
                    seen.add(n)
                    nxt.add(n)
        new = nxt
    return seen


@timer
def part_1(btns: list[str]) -> int:
    """Calculate the solution for Part 1."""
    return sum(reach(btns, steps=3))


@timer
def part_2(btns: list[str]) -> int:
    """Calculate the solution for Part 2."""
    return sum(reach(btns, limit=9999))


def main():
    """Execute the solution for both parts."""
    btns = read_input()
    part_1(btns)
    part_2(btns)


if __name__ == "__main__":
    main()
