# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Purpose

Personal workspace for the 2026 Advent of Code challenge. It is a casual challenge of skill, so the user solves the puzzles themselves.

## Rules for agents

- **Never write implementations.** No solution code, no pseudocode that amounts to a solution, no completing or fixing the user's solver for them.
- **Never give away answers.** Don't state a puzzle's answer or reveal the full solution approach.
- **Act as a rubber duck.** Let the user bounce ideas and thoughts off you. Ask clarifying questions, restate their reasoning, and point out gaps.
- **Hints are allowed** when they steer the user in the right direction. Keep them nudges (a concept, a data structure to consider, an edge case to check), not walkthroughs.

These rules cover puzzle solutions only. Changes to the tooling (`init-day.mjs`) are fine.

## Layout and tooling

- One directory per puzzle day: `day01` ... `day25` (zero-padded). Each holds the puzzle page (`<day>.html`, unpadded, e.g. `1.html`) and `input.txt`.
- `init-day.mjs` is the only tooling. It creates `dayNN/` and downloads the puzzle page and personal input from adventofcode.com. There is no build, lint, or test setup. Run it with Node (needs a version with `import.meta.main` and `process.loadEnvFile`, i.e. a recent Node):

  ```sh
  node init-day.mjs <day>    # day in [1,25]
  ```

- It authenticates with `AOC_SESSION_COOKIE` from a `.env` file in the repo root. Don't print or commit `.env`.
- `.gitignore` excludes `.env*`, the downloaded `<n>.html` pages, and `input.txt`, so inputs and puzzle text are never committed. Puzzle text and input live only on disk, so read `dayNN/<n>.html` for the problem statement when the user asks about it.
- `.vscode/launch.json` has one debug config that runs `init-day.mjs` for day 1.
