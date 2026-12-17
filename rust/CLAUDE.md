# Advent of Code 2026 in Rust

Solutions to [Advent of Code 2026](https://adventofcode.com/2026), one binary per day.

## Layout

- `src/lib.rs`: shared helpers (`read_input`, `read_words`, `read_chars`, `read_grid`, `time`, `parse_or_panic`).
- `src/bin/dayNN.rs`: the solution for day `NN`, with `part1` and `part2`.
- `src/bin/dayNN.txt`: the real puzzle input.
- `src/bin/dayNN_test.txt`: the example input from the puzzle text.

Run a day with `cargo run --release --bin dayNN`.

## What each day's binary does

1. Reads the example and the real input via `read_input`.
2. Asserts `part1` and `part2` on the example against the answers from the puzzle text.
3. Runs both parts on the real input through `time`, which prints the answer and the elapsed time.

New days follow the shape of the latest existing one (e.g. `day10.rs`).

## Input files

Do not read the `.txt` files in `src/bin` unless the user asks you to. They are large and rarely needed.
Ask the user for the specific detail you need instead.
