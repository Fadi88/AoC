"""
Advent of Code 2026 - Day 3
"""

import functools
import os
import time
from collections import defaultdict
from itertools import permutations

Point = tuple[int, int]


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


def read_input() -> set[Point]:
    """Return the set of trees as (x, y) points, x being the row and y the column."""
    input_path = os.path.join(os.path.dirname(__file__), "input.txt")
    with open(input_path, "r", encoding="utf-8") as f:
        return {
            (x, y)
            for x, line in enumerate(f)
            for y, ch in enumerate(line)
            if ch == "#"
        }


@timer
def part_1(trees: set[Point]) -> int:
    """Count grid-aligned squares with a tree at each of the four corners."""
    rows = defaultdict(list)
    for x, y in trees:
        rows[x].append(y)

    return sum(
        (x + right - left, left) in trees and (x + right - left, right) in trees
        for x, cols in rows.items()
        for left, right in permutations(cols, 2)
        if left < right
    )


@timer
def part_2(trees: set[Point]) -> int:
    """Count squares at any rotation with a tree at each of the four corners."""
    total = 0
    for (x1, y1), (x2, y2) in permutations(trees, 2):
        dx, dy = x2 - x1, y2 - y1
        if (
            dx >= 0
            and dy > 0
            and (x1 + dy, y1 - dx) in trees
            and (x2 + dy, y2 - dx) in trees
        ):
            total += 1
    return total


def main():
    """Execute the solution for both parts."""
    trees = read_input()
    part_1(trees)
    part_2(trees)


if __name__ == "__main__":
    main()
