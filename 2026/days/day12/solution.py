"""
Advent of Code 2026 - Day 12
"""

import functools
import heapq
import math
import os
import time
from collections import defaultdict, deque

# pylint: disable=fixme

MOVES = [-1j, 1, 1j, -1]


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


def read_input() -> dict:
    """Read and parse the input file."""
    input_path = os.path.join(os.path.dirname(__file__), "input.txt")
    rooms = {}
    with open(input_path, "r", encoding="utf-8") as f:
        blocks = [block.strip() for block in f.read().strip().split("\n\n")]
    for i in range(0, len(blocks), 3):
        header, recursive, mundane = blocks[i : i + 3]
        name = header.split('"')[1]
        rooms[name] = ({}, set())
        for r, (names, cells) in enumerate(zip(recursive.splitlines(), mundane.splitlines())):
            for c, (ch, cell) in enumerate(zip(names, cells)):
                rooms[name][0][c + r * 1j] = ch
                if cell == ".":
                    rooms[name][1].add(c + r * 1j)
    return rooms


@timer
def part_1(data: dict) -> int:  # pylint: disable=too-many-locals,too-many-branches
    """Calculate the solution for Part 1."""
    size = math.isqrt(len(data["T"][0]))
    half = size // 2
    doors = [half * (1 + 1j) + half * move for move in MOVES]
    tables = defaultdict(list)
    for name, (_, floor) in data.items():
        for door in doors:
            seen = defaultdict(lambda: math.inf, {door: 0})
            queue = deque([door])
            while queue:
                pos = queue.popleft()
                for move in MOVES:
                    nxt = pos + move
                    if nxt in floor and nxt not in seen:
                        seen[nxt] = seen[pos] + 1
                        queue.append(nxt)
            tables[name].append([seen[other] for other in doors])
    starts = [[(door, side)] for side, door in enumerate(doors)]
    starts.append([(r * 1j, 3) for r in range(size)])
    for _ in range(9):  # pylint: disable=too-many-nested-blocks
        expanded = defaultdict(list)
        crossing = {}
        for name, (layout, _) in data.items():
            for sources in starts:
                dist = defaultdict(lambda: math.inf)
                heap = [(0, pos.imag, pos.real, side) for pos, side in sources]
                while heap:
                    d, r, c, side = heapq.heappop(heap)
                    pos = c + r * 1j
                    if (pos, side) in dist:
                        continue
                    dist[(pos, side)] = d
                    for other, step in enumerate(tables[layout[pos]][side]):
                        if step < math.inf:
                            heapq.heappush(heap, (d + step, r, c, other))
                    nxt = pos + MOVES[side]
                    if nxt in layout:
                        heapq.heappush(heap, (d + 1, nxt.imag, nxt.real, (side + 2) % 4))
                expanded[name].append([dist[key] for key in zip(doors, range(4))])
            crossing[name] = min(dist[(size - 1 + r * 1j, 1)] for r in range(size))
        tables = expanded
    return crossing["T"]


def main():
    """Execute the solution for both parts."""
    input_data = read_input()
    part_1(input_data)


if __name__ == "__main__":
    main()
