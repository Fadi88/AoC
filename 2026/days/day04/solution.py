"""
Advent of Code 2026 - Day 4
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


def read_input() -> list[str]:
    """Return the list of barcodes, one per line."""
    input_path = os.path.join(os.path.dirname(__file__), "input.txt")
    with open(input_path, "r", encoding="utf-8") as f:
        return f.read().split()


def min_period(barcode: str) -> int:
    """Smallest period where every position class mod p holds at most one known color."""
    for p in range(1, len(barcode)):
        if all(len(set(barcode[k::p]) - {"?"}) in {0, 1} for k in range(p)):
            return p
    return len(barcode)


@timer
def part_1(barcodes: list[str]) -> int:
    """Total the fewest instructions needed to reprint every barcode."""
    return sum(map(min_period, barcodes))


@timer
def part_2(barcodes: list[str]) -> int:
    """Fewest instructions to reprint all lines joined into one barcode."""
    return min_period("".join(barcodes))


def main():
    """Execute the solution for both parts."""
    barcodes = read_input()
    part_1(barcodes)
    part_2(barcodes)


if __name__ == "__main__":
    main()
