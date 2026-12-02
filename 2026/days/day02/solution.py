"""
Advent of Code 2026 - Day 2
"""

import os
import time
import functools
from collections import Counter

# pylint: disable=fixme

COLORS = "roygbv"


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


@timer
def part_1(data: str) -> int:
    """Calculate the solution for Part 1."""
    cc = 0
    s = 0
    for ch in data:
        nc = COLORS.index(ch)
        delta = (nc - cc) % 6
        s += delta if delta != 0 else 6
        cc = nc
    return s


@timer
def part_2(data: str) -> int:
    """Calculate the solution for Part 2."""
    moves = {
        c: {COLORS[(i + delta) % 6]: delta for delta in range(6, 0, -1)}
        for i, c in enumerate(COLORS)
    }
    counts = Counter(data)
    cc = "r"
    s = 0
    for _ in range(len(data)):
        for ch, delta in moves[cc].items():
            if counts[ch]:
                counts[ch] -= 1
                s += delta
                cc = ch
                break
    return s


@timer
def part_2_max(data: str) -> int:
    """Calculate the solution for Part 2 without simulating."""
    k = max(-COLORS.index(ch) % 6 for ch in set(data))
    return 6 * len(data) - k


def main():
    """Execute the solution for both parts."""
    input_data = read_input()
    part_1(input_data)
    part_2(input_data)
    part_2_max(input_data)


if __name__ == "__main__":
    main()
