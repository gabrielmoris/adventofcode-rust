# Advent of Code in Rust

A small runner for [Advent of Code](https://adventofcode.com) puzzles in Rust. Each day lives in its own folder with its solution, its example and its input, and you run it from the command line by year and day.

Adding a new day is just creating a folder for the year inside of challenges with this pattern `y<year>` and inside the days `day<N>` The build script will list all available years and days automatically.

## Requirements

Only Rust (`cargo`). If you don't have it yet, install it from [rustup.rs](https://rustup.rs). There are no other dependencies.

## Getting started

The `template` branch is a clean starting point with no solutions in it. Clone only that branch, and the year and happy coding.

## Running a day

Interactive: the program asks for the year, the day, and which file to use.

```sh
cargo run
```

With arguments: no questions.

```sh
cargo run -- 2026 1 example   # day 1 of 2026 with example.txt
cargo run -- 2026 1 .         # day 1 of 2026 with input.txt
cargo run                     # the program will ask for year, day and input
```

The output shows both parts:

```
Result 1: 1234
Result 2: not implemented yet
```

## Project structure

```
build.rs                      ← finds every day and registers it (you don't touch this)
src/
  main.rs                     ← reads year/day/file, loads the file, runs the day
  challenges/
    y2026/
      day1/
        mod.rs                ← your solution
        example.txt           ← the example from the puzzle text
        input.txt             ← your personal puzzle input
      day2/
        ...
```

## Adding a new day

1. Create the folder `src/challenges/y<YEAR>/day<N>/`, for example `src/challenges/y2026/day2/`.
2. Add `example.txt` (copied from the puzzle text) and `input.txt` (from the puzzle's input page).
3. Add `mod.rs` with exactly these two functions:

```rust
pub fn run1(input: &str) -> Option<String> {
    // part 1
    None
}

pub fn run2(_input: &str) -> Option<String> {
    // part 2
    None
}
```

4. Run it: `cargo run -- 2026 2 example`.

That's all. A new year works the same way: create `src/challenges/y2027/` and put day folders in it.

### The rules for `mod.rs`

- The functions must be called exactly `run1` and `run2`.
- Both take `&str` (the whole file as text) and return `Option<String>`.
- Return `None` while a part isn't solved yet. The program prints "not implemented yet".
- Return `Some(answer.to_string())` when it is.
- Folder names must be `y` + year and `day` + number (`y2026`, `day1`, `day12`). Other folders are ignored.

## Troubleshooting

**The error points to `solutions.rs` in `target/`.** That file is generated, so don't edit it. The real problem is in one of your day's `mod.rs`. Usually it's one of these:

- `cannot find value run1 in module y2026_day2`: the function is missing or has a different name (for example `run` instead of `run1`).
- `non-primitive cast ... as fn(&str) -> Option<String>`: the function returns something other than `Option<String>`, for example a plain `String`.

**`Could not read the file at ...`**: the `example.txt` or `input.txt` for that day doesn't exist, or the folder name is wrong.

**`There is no solution yet for 2026 day 3`**: the folder exists but has no `mod.rs`, or the folder name doesn't match the pattern.
