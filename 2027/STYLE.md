# AoC 2027 coding style

## Workflow

- Fetch the puzzle and input with the AoC tools, then solve part 1 in Python first.
- Never submit an answer until told to.
- Test against the puzzle's example before running the real input.
- Port to Rust only when asked, keeping the same approach as the Python solution.

## Python

- Start from the day's template (`days/template/solution.py`) and keep its structure:
  `timer`, `read_input`, `part_1`, `part_2`, `main`.
- Don't change the docstrings, and don't add new ones beyond what the template has.
- No comments in the code. Keep the template's `# pylint: disable=fixme` line.
- Keep the number of functions small: put the logic inside `part_1` / `part_2`
  instead of adding helpers.
- Do all parsing in `read_input`, in a single loop, and pass the parsed data to
  both parts (change the `data` type hint to match).
- Store grids sparsely in sets (or dicts) of positions, never as full 2D arrays.
  Walls and empty space don't need to be stored.
- Use complex numbers for grid positions, written as `c + r * 1j`, not
  `complex(c, r)`.
- Put the moves in a module-level list at the top of the file, e.g.
  `MOVES = [1, -1, 1j, -1j]`.
- Don't use the walrus operator `:=`.
- Prefer the fast algorithm when the brute force is slow (e.g. A* over BFS for
  big searches). Stop a run that takes too long rather than waiting on it.
- Keep heap entries minimal: no tie-breaker counter when the state already
  compares safely.
- Lint with pylint using the year's `.pylintrc` and aim for 10/10. Silence
  `too-many-locals` with a comment on the function line:
  `def part_1(data: list) -> int:  # pylint: disable=too-many-locals`

## Rust

- Use the day's crate scaffold (`src/lib.rs`, `src/bin/dayNN.rs`, `benches/bench.rs`)
  and keep `parse`, `part_1`, `part_2` and the tests module.
- Same algorithm as the Python; flat `Vec` grids and bitmasks are fine for speed.
- Must pass `cargo clippy` with no warnings and be formatted with `cargo fmt`.

## Benchmarks

- Compare Python (`@timer` output), Rust debug (`cargo bench --profile dev`) and
  Rust release (`cargo bench`) in one table: one row per part.
