# Advent of Code

![AoC Banner](.github/assets/banner.png)

![Language](https://img.shields.io/badge/Language-Python%20%7C%20Rust%20%7C%20C%2B%2B-blue?style=for-the-badge&logo=python)
[![License](https://img.shields.io/badge/license-Unlicense-blue?style=for-the-badge)](LICENSE)
![CI](https://img.shields.io/github/actions/workflow/status/Fadi88/AoC/lint.yml?style=for-the-badge&label=Lint)
![Stars](https://img.shields.io/github/stars/Fadi88/AoC?style=for-the-badge)

My solutions to [Advent of Code](https://adventofcode.com), mostly in Python and Rust. I try to keep the code readable and the algorithms simple, and I use the puzzles to try out language features.

## Contents
- [Quick start](#quick-start)
- [2026 progress](#2026-progress)
- [Past years](#past-years)
- [License](#license)

## Quick start

Setup instructions are in [SETUP.md](SETUP.md).

To check that every day has a solution:
```bash
python check.py
```

## 2026 progress

Written in Python and Rust, aiming for fast, idiomatic solutions.

| Day | Puzzle | Python | Rust |
| :-: | :--- | :-: | :-: |
| 01 | [Dusty Shed](https://adventofcode.com/2026/day/1) | [Solution](2026/days/day01/solution.py) <br> P1: 191µs<br> P2: 66µs | [Solution](2026/days/day01/src/lib.rs) <br> P1: 29µs<br> P2: 29µs |
| 02 | [Fulminating Farmland](https://adventofcode.com/2026/day/2) | [Solution](2026/days/day02/solution.py) <br> P1: 59µs<br> P2: 155µs<br> P3: 8µs | [Solution](2026/days/day02/src/lib.rs) <br> P1: 1µs<br> P2: 3µs |
| 03 | [Foggy Forest](https://adventofcode.com/2026/day/3) | [Solution](2026/days/day03/solution.py) <br> P1: 732µs<br> P2: 102.18ms | [Solution](2026/days/day03/src/lib.rs) <br> P1: 276µs<br> P2: 20.26ms |
| 04 | [Perilous Pier](https://adventofcode.com/2026/day/4) | [Solution](2026/days/day04/solution.py) <br> P1: 3.14ms<br> P2: 1.52ms | [Solution](2026/days/day04/src/lib.rs) <br> P1: 45µs<br> P2: 40µs |
| 05 | [Rhythmic Factory](https://adventofcode.com/2026/day/5) | [Solution](2026/days/day05/solution.py) <br> P1: 43µs<br> P2: 9.76ms | [Solution](2026/days/day05/src/lib.rs) <br> P1: 9µs<br> P2: 2.78ms |
| 06 | [Obscured Airfield](https://adventofcode.com/2026/day/6) | [Solution](2026/days/day06/solution.py) <br> P1: 705µs<br> P2: 1.11ms | [Solution](2026/days/day06/src/lib.rs) <br> P1: 442µs<br> P2: 584µs |
| 07 | [Lava Flows](https://adventofcode.com/2026/day/7) | [Solution](2026/days/day07/solution.py) <br> P1: 767µs<br> P2: 15.87ms | [Solution](2026/days/day07/src/lib.rs) <br> P1: 101µs<br> P2: 2.71ms |
| 08 | [Word Pass](https://adventofcode.com/2026/day/8) | [Solution](2026/days/day08/solution.py) <br> P1: 152µs<br> P2: 23µs | [Solution](2026/days/day08/src/lib.rs) <br> P1: 1µs<br> P2: 1µs |
| 09 | [Peaceful Parlor](https://adventofcode.com/2026/day/9) | [Solution](2026/days/day09/solution.py) <br> P1: 125.23ms<br> P2: 214.83ms | [Solution](2026/days/day09/src/lib.rs) <br> P1: 1.17ms<br> P2: 2.06ms |
| 10 | [Icy Expanse](https://adventofcode.com/2026/day/10) | [Solution](2026/days/day10/solution.py) <br> P1: 976µs<br> P2: 847.56ms | [Solution](2026/days/day10/src/lib.rs) <br> P1: 36µs<br> P2: 91.76ms |
| 11 | [Sprawling Warehouse](https://adventofcode.com/2026/day/11) | [Solution](2026/days/day11/solution.py) <br> P1: 12µs<br> P2: 137.57ms | [Solution](2026/days/day11/src/lib.rs) <br> P1: 19µs<br> P2: 5.67ms |
| 12 | [Unfathomable Workshop](https://adventofcode.com/2026/day/12) | [Solution](2026/days/day12/solution.py) <br> P1: 681.13ms | [Solution](2026/days/day12/src/lib.rs) <br> P1: 36.68ms |

<!-- benchmark-env --> _Measured 2026-12-12 on Apple M5, Darwin Darwin Kernel Version 27.2.0: Wed Oct 14 23:48:06 PDT 2026; root:xnu-13432.41.4~25/RELEASE_ARM64_T8142. Python 3.15.2: median of 5 runs. rustc 1.100.1: Criterion estimate (`cargo bench --bench bench`). Reproduce with `python update_benchmarks.py --all`._

## Past years

I've done every year since 2015:

| Year | Language(s) | Notes |
| :---: | :--- | :--- |
| [2025](2025/) | Python, Rust | First 12-day event. |
| [2024](2024/) | Python, Rust | |
| [2023](2023/) | Python, Rust | Rust for 13 of the days. |
| [2022](2022/) | Python, Rust | |
| [2021](2021/) | Python, Rust | First year trying Rust. |
| [2020](2020/) | Python | |
| [2019](2019/) | C++ | Day 20 in Python. |
| [2018](2018/) | Python, C++ | Days 1-2 in C++. |
| [2017](2017/) | Python | |
| [2016](2016/) | Python | |
| [2015](2015/) | Python | The first one. |

## License

Released into the public domain under [The Unlicense](https://unlicense.org). See [LICENSE](LICENSE).
