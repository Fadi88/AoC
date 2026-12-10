"""
Advent of Code 2026 - Day 10
"""

import functools
import heapq
import os
import time
from collections import defaultdict, deque

# pylint: disable=fixme

MOVES = [1, -1, 1j, -1j]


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
    with open(input_path, "r", encoding="utf-8") as f:
        regions = []
        for region in f.read().strip().split("\n\n"):
            tiles = defaultdict(set)
            for r, row in enumerate(region.splitlines()):
                for c, ch in enumerate(row):
                    tiles[ch].add(c + r * 1j)
            open_cells = tiles["."] | tiles["@"] | tiles["S"]
            regions.append((tiles["@"], tiles["S"], open_cells))
        return regions


@timer
def part_1(data: list) -> int:  # pylint: disable=too-many-locals
    """Calculate the solution for Part 1."""
    total = 1
    for robots, shelters, open_cells in data:
        best = {frozenset(): 0}
        for robot in robots:
            seen, queue = {robot: 0}, deque([robot])
            while queue:
                p = queue.popleft()
                for d in MOVES:
                    if p + d in open_cells and p + d not in seen:
                        seen[p + d] = seen[p] + 1
                        queue.append(p + d)
            nxt = {}
            for taken, cost in best.items():
                for s in shelters & seen.keys() - taken:
                    key = taken | {s}
                    nxt[key] = min(nxt.get(key, float("inf")), cost + seen[s])
            best = nxt
        total *= min(best.values())
    return total


@timer
def part_2(data: list) -> int:  # pylint: disable=too-many-locals
    """Calculate the solution for Part 2."""
    total = 1
    for robots, shelters, open_cells in data:
        dist, queue = dict.fromkeys(shelters, 0), deque(shelters)
        while queue:
            p = queue.popleft()
            for d in MOVES:
                if p + d in open_cells and p + d not in dist:
                    dist[p + d] = dist[p] + 1
                    queue.append(p + d)
        start = frozenset(robots)
        seen = {start: 0}
        heap = [(max(dist[p] for p in start), 0, start)]
        while heap:
            f, g, state = heapq.heappop(heap)
            if f == g:
                total *= g
                break
            if g > seen[state]:
                continue
            for d in MOVES:
                nxt = frozenset(p + d if p + d in open_cells else p for p in state)
                if seen.get(nxt, g + 2) > g + 1:
                    seen[nxt] = g + 1
                    h = max(dist[p] for p in nxt)
                    heapq.heappush(heap, (g + 1 + h, g + 1, nxt))
    return total


def main():
    """Execute the solution for both parts."""
    input_data = read_input()
    part_1(input_data)
    part_2(input_data)


if __name__ == "__main__":
    main()
