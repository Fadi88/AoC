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
| 01 | [Dusty Shed](https://adventofcode.com/2026/day/1) | [Solution](2026/days/day01/solution.py) <br> P1: 245µs<br> P2: 120µs | [Solution](2026/days/day01/src/lib.rs) <br> P1: 67µs<br> P2: 66µs |
| 02 | [Fulminating Farmland](https://adventofcode.com/2026/day/2) | [Solution](2026/days/day02/solution.py) <br> P1: 95µs<br> P2: 199µs<br> P3: 7µs | [Solution](2026/days/day02/src/lib.rs) <br> P1: 2µs<br> P2: 4µs |
| 03 | [Foggy Forest](https://adventofcode.com/2026/day/3) | [Solution](2026/days/day03/solution.py) <br> P1: 1.79ms<br> P2: 242.17ms | [Solution](2026/days/day03/src/lib.rs) <br> P1: 396µs<br> P2: 26.47ms |
| 04 | [Perilous Pier](https://adventofcode.com/2026/day/4) | [Solution](2026/days/day04/solution.py) <br> P1: 7.90ms<br> P2: 3.47ms | [Solution](2026/days/day04/src/lib.rs) <br> P1: 169µs<br> P2: 123µs |
| 05 | [Rhythmic Factory](https://adventofcode.com/2026/day/5) | [Solution](2026/days/day05/solution.py) <br> P1: 98µs<br> P2: 29.00ms | [Solution](2026/days/day05/src/lib.rs) <br> P1: 25µs<br> P2: 6.40ms |

<!-- benchmark-env --> _Measured 2026-12-06 on 13th Gen Intel(R) Core(TM) i9-13900K, Windows 10.0.29716. Python 3.11.9: median of 5 runs. rustc 1.91.1: Criterion estimate (`cargo bench --bench bench`). Reproduce with `python update_benchmarks.py --all`._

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
