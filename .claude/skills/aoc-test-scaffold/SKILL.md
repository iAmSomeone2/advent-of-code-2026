---
name: aoc-test-scaffold
description: Scaffold a barebones `#[cfg(test)] mod tests {}` in an Advent of Code day's `dayNN/src/lib.rs` from the example data in that day's puzzle text (`dayNN/N.md`) — each example transcribed verbatim into a `TestCase { input, expected, description }` array with the answer the puzzle states. Use this whenever the user asks to set up tests, add test cases, pull in/copy the examples, scaffold a test module, or "add part two's examples" for a day in this workspace — even if they just say "test stubs for day 4" or "grab the examples".
---

# AoC test-module scaffold

This repo is a personal Advent of Code workspace where the user solves every puzzle themselves (root `CLAUDE.md`). Transcribing example data is tedious and error-prone, so this skill does that part — and **only** that part. Everything that requires understanding the puzzle (what to call, how to parse, why an example has its answer) stays with the user.

## 1. Pick the day

Use the `lib.rs` the user has open or names. Otherwise use the highest-numbered `dayNN/` that has a puzzle `.md`. Say which day you picked.

## 2. Extract the examples

```sh
python3 .claude/skills/aoc-test-scaffold/scripts/extract_examples.py dayNN/N.md
```

It prints every `<pre><code>` block as a ready-to-paste Rust literal (tags like `<em>` stripped, entities decoded, trailing newline dropped, `r#`/`r##` chosen to be safe), tagged with part 1/2 and the prose before and after it. **Paste the literals as printed** — don't retype grids by hand; inline highlighting such as `.<em>#</em>#.<em>#</em>` is exactly where hand-copying goes wrong.

Then read the prose (and the `.md` itself where the snippets are cut off) to decide what each block is:
- **Example input** — looks like a puzzle input. Scaffold it.
- **Illustration** — step-by-step diagrams, annotated traces (`^ robot travels…`), worked tables. Skip these; they aren't inputs.
- **Inline examples** — some puzzles give inputs only inside prose `<code>` (e.g. "A robot with program `roygbv` would travel 11"). Scaffold those too, as plain `"…"` strings.

A "before" line that is empty means the block continues the previous block's group (e.g. "each of these maps contains one square:" covers several blocks in a row).

## 3. Write the module

Put every example for a part into **one array of a single `TestCase` struct**: one type for all the data, and a `description` so a failing case names itself in test output. This is the user's preferred shape:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase {
        input: &'static str,
        expected: usize,
        description: &'static str,
    }

    const PART_ONE_CASES: &[TestCase] = &[
        TestCase {
            input: r#"#...#
.....
#...#"#,
            expected: 1,
            description: "one square #1",
        },
        TestCase {
            input: "obbvb",
            expected: 16,
            description: "program obbvb",
        },
    ];
}
```

- **Raw strings for multi-line data**, never `\n` escapes: start right after `r#"`, continuation lines flush left (indentation would become part of the data). Single-line inputs are plain `"…"`. Use the script's literal as printed.
- Arrays are `PART_ONE_CASES` and, once part two is in the `.md`, `PART_TWO_CASES` sharing the same struct. If part two reuses part one's input with a new stated answer, repeat the input literal in a `PART_TWO_CASES` entry.
- `expected` is an unsigned integer (`usize`, or `u64` if a stated answer could overflow 32 bits) unless the stated answers are clearly something else (a string → `&'static str`, a negative → `i64`). One type per struct; if the two parts need different types, use two structs (`PartOneCase`, `PartTwoCase`).
- `description` uses the puzzle's own wording plus an index when several share it (`"one square #3"`, `"program vrvbvg"`). It identifies the case; it must not explain the answer.
- Order follows the puzzle text. Keep `use super::*;` and nothing else at the top.
- An input with no stated answer can't be a `TestCase`; skip it and mention it in your reply.

### What stays out (and why)

The repo rules only let agents touch tests once the user has shown they understand the puzzle. Pure transcription is safe; anything beyond it starts solving the puzzle for them.
- No `#[test]` functions, no calls to `part_one`/helpers, no parsing into typed structures — how the data gets used is the user's design.
- Expected values **only where the text states them** — never compute one the puzzle leaves unstated, even if it looks easy.
- No comments explaining *why* an example has its answer (e.g. which corners form the square).
- Part two examples only once part two is actually in the `.md`.
- Don't add `#[allow(dead_code)]` or similar; unused-const warnings are expected until the user writes tests.

## 4. If a test module already exists

Never create a second `mod tests`. Merge into the existing one in **its** shape: if the user already has grouped consts like `ONE_SQ_INPUTS: &[&str]`, extend those rather than converting to `TestCase` (offer the conversion in your reply instead); if they have a `TestCase` array, append to it. Keep the user's names, order, and any tests they've written; add only examples that aren't already there (compare content, not names); touch nothing outside the module. If the user's data already covers everything, say so and change nothing.

## 5. Verify

```sh
cargo test -p aoc_2026_dayNN --no-run
```

It must compile (warnings about unused consts are fine). Then reply briefly: which day, which consts were added (name + count), and anything skipped as an illustration.
