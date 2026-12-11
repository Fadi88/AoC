"""
Advent of Code 2026 - Day 11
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


def read_input() -> list:
    """Read and parse the input file."""
    input_path = os.path.join(os.path.dirname(__file__), "input.txt")
    program = []
    with open(input_path, "r", encoding="utf-8") as f:
        for line in f.read().strip().splitlines():
            parts = line.split()
            add = parts[2] == "acc"
            x = int(parts[4] if add else parts[2])
            cond, y = (parts[7], int(parts[8])) if len(parts) > 5 else (None, 0)
            program.append((add, x, cond, y))
    return program


def _merge_ranges(ranges: list) -> list:
    merged = []
    for a, b in sorted(ranges):
        if merged and a <= merged[-1][1] + 1:
            merged[-1] = (merged[-1][0], max(merged[-1][1], b))
        else:
            merged.append((a, b))
    return merged


@timer
def part_1(data: list) -> int:
    """Calculate the solution for Part 1."""
    acc = 2026
    for add, x, cond, y in data:
        if cond == "<" and not acc < y or cond == ">" and not acc > y:
            continue
        acc = acc + x if add else x - acc
    return acc


@timer
def part_2(data: list) -> int:
    """Calculate the solution for Part 2."""
    bound = 10**30
    ranges = [(2026, 2026)]
    for add, x, cond, y in reversed(data):
        lo_c, hi_c = -bound, bound
        if cond == "<":
            hi_c = y - 1
        elif cond == ">":
            lo_c = y + 1
        found = []
        for a, b in ranges:
            pa, pb = (a - x, b - x) if add else (x - b, x - a)
            if max(pa, lo_c) <= min(pb, hi_c):
                found.append((max(pa, lo_c), min(pb, hi_c)))
            if cond == "<" and max(a, y) <= b:
                found.append((max(a, y), b))
            if cond == ">" and a <= min(b, y):
                found.append((a, min(b, y)))
        ranges = _merge_ranges(found)
    return sum(b - a + 1 for a, b in ranges)


def main():
    """Execute the solution for both parts."""
    input_data = read_input()
    part_1(input_data)
    part_2(input_data)


if __name__ == "__main__":
    main()
