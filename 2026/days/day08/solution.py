"""
Advent of Code 2026 - Day 8
"""

import functools
import math
import os
import re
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


def parse(data: str) -> tuple[str, int, int]:
    """Parse input."""
    seed = re.search(r"Seed: (\w+)", data)[1]
    start = int(re.search(r"Password start: (\d+)", data)[1])
    length = int(re.search(r"Password length: (\d+)", data)[1])
    return seed, start, length


def letter(seed: str, p: int) -> str:
    """Get letter."""
    while p >= len(seed):
        q = p - len(seed)
        k = (math.isqrt(8 * q + 1) - 1) // 2
        p = 2 * k - (q - k * (k + 1) // 2)
    return seed[p]


@timer
def part_1(data: str) -> str:
    """Calculate the solution for Part 1."""
    seed, start, length = parse(data)
    s = list(seed)
    n = 1
    while len(s) < start + length - 1:
        s.extend(reversed(s[n - 1 : 2 * n - 1]))
        n += 1
    return "".join(s[start - 1 : start - 1 + length])


@timer
def part_2(data: str) -> str:
    """Calculate the solution for Part 2."""
    # Every letter past the seed is a copy of an earlier one, so trace p back:
    # 1. After k steps the length is S + 1 + 2 + ... + k = S + k(k+1)/2.
    # 2. Let q = p - S. The last finished step is the largest k with k(k+1)/2 <= q.
    #    Solving k^2 + k - 2q <= 0 gives k = (isqrt(8q + 1) - 1) // 2.
    # 3. p sits in step k+1's block at offset = q - k(k+1)/2.
    # 4. Step k+1 copied positions k..2k reversed, so p came from 2k - offset.
    # 5. Repeat until p < S, then return seed[p].
    seed, start, length = parse(data)
    start += 100000000000000
    return "".join(letter(seed, p) for p in range(start - 1, start - 1 + length))


def main():
    """Execute the solution for both parts."""
    input_data = read_input()
    part_1(input_data)
    part_2(input_data)


if __name__ == "__main__":
    main()
