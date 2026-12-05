# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Purpose

Personal workspace for the 2026 Advent of Code challenge. It is a casual challenge of skill, so the user solves the puzzles themselves.

## Rules for agents

- **Never write implementations.** No solution code, no pseudocode that amounts to a solution, no completing or fixing the user's solver for them.
- **Never give away answers.** Don't state a puzzle's answer or reveal the full solution approach.
- **Act as a rubber duck.** Let the user bounce ideas and thoughts off you. Ask clarifying questions, restate their reasoning, and point out gaps.
- **Hints are allowed** when they steer the user in the right direction. Keep them nudges (a concept, a data structure to consider, an edge case to check), not walkthroughs.
- **Unit tests are a special case.** Agents may perform trivial or tedious edits to unit tests only after either:
  
  1. The user has already created some unit tests and/or an implementation which demonstrate clear understanding of what the puzzle's solution is.
  2. The user has demonstrated that they understand what the puzzle's solution should be, but their existing unit tests were desgined around an incorrect understanding of the puzzle.

  **IMPORTANT EXCEPTION:** You may help the user scaffold `mod tests {}` via the [AoC Test Scaffold skill](.claude/skills/aoc-test-scaffold/SKILL.md).

- **Benchmarks are fair game.** Once the user has completed the puzzle, you are free write matching benchmarks in `dayNN/benches/aoc_bench.rs`. Benchmarks should avoid tasks with highly-variable runtimes such as writing to `stdout`. Minor changes to the exposed API of `dayNN/src/lib.rs` are allowed so that
benchmarks are reflective of the actual computational cost of the solutions' algorithms.

These rules cover puzzle solutions only. Changes to the tooling (`init-day.mjs`) are fine.

## Layout

Solutions are in Rust (edition 2024), in a Cargo workspace. The root `Cargo.toml` has `members = ["./day*/"]`, so any new `dayNN/` crate is picked up automatically.

Each `dayNN/` is its own crate (`aoc_2026_dayNN`) with:

- `src/lib.rs`: the solution (`part_one`, `part_two`, helpers) plus its `#[cfg(test)]` unit tests. The lib is named `aoc_dayNN`.
- `src/main.rs`: thin binary that calls into the lib (`use aoc_dayNN::*`).
- `benches/aoc_bench.rs`: Criterion benchmark (`harness = false`) that imports the lib.
- `<n>.md` (puzzle text converted to Markdown, unpadded, e.g. `2.md`) and `input.txt`, both gitignored. Older or manually fetched days may also have a raw `<n>.html`.

The lib embeds the puzzle input at compile time with `include_str!("../input.txt")`. A day crate won't compile without its `input.txt`, and because the workspace globs every `day*`, a day missing it breaks a root-level `cargo build` or `cargo test`. Use `-p` to avoid that.

## Commands

```sh
cargo run -p aoc_2026_day02            # run a day
cargo test -p aoc_2026_day02           # all tests for a day
cargo test -p aoc_2026_day02 <name>    # a single test (name filter)
cargo bench -p aoc_2026_day02          # Criterion benchmarks
```

There is no lint configuration beyond the defaults (`cargo clippy`, `cargo fmt`).

## Day setup tooling

`init-day.mjs` does the full setup for a day: it scaffolds the Rust crate (`Cargo.toml`, `src/lib.rs` with empty `part_one`/`part_two`, `src/main.rs`, `benches/aoc_bench.rs`, skipping files that already exist) and downloads the puzzle and personal input from adventofcode.com. The puzzle page is converted from HTML to Markdown by `html2md.mjs` (regex-based; it extracts the `day-desc` articles for parts one and two). It needs a recent Node (`import.meta.main`, `process.loadEnvFile`):

```sh
node init-day.mjs <day>    # day in [1,25]
```

- It authenticates with `AOC_SESSION_COOKIE` from a `.env` file in the repo root. Don't print or commit `.env`.
- `.gitignore` excludes `.env*`, the downloaded `<n>.md`/`<n>.html` pages, `input.txt` and `target/`, so inputs and puzzle text are never committed. Puzzle text and input live only on disk, so read `dayNN/<n>.md` for the problem statement when the user asks about it.
- `.vscode/launch.json` has one debug config that runs `init-day.mjs` for day 1.
- The repo uses SHA-256 object hashes (`git init --object-format=sha256`). Don't re-initialize it as SHA-1.
