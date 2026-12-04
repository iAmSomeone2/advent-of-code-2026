---
name: aoc-bench-perf
description: Write Criterion benchmarks for a finished Advent of Code day in this workspace (dayNN/benches/aoc_bench.rs), run them, and review the solution's performance with ranked optimization ideas. Use this whenever the user asks to benchmark a day, create/update benchmarks, asks why a part is slow, how to make a solution faster, what could be optimized, or reports that they changed a solution and want to see the new numbers — even if they don't say "benchmark" explicitly (e.g. "how fast is day 3?", "can part two be quicker?").
---

# AoC benchmarks and performance review

This repo is a personal Advent of Code workspace where the user solves every puzzle themselves (see the root `CLAUDE.md`). Benchmarks and performance discussion are allowed **only after a day is finished**, and even then the user writes the optimized code. Your job is to measure accurately, explain where the time goes, and point at better approaches — then measure again after the user changes things.

## 1. Confirm the day is finished

Before anything else, check that both parts are solved. Good signals:
- `git log --oneline` has a commit like `Day NN - Part 02` (or the user says it's done).
- `part_two` in `dayNN/src/lib.rs` is implemented, not an empty stub.

If part two isn't done, stop and say so. Benchmarks and optimization hints for an unfinished puzzle can leak the solution approach, which breaks the user's rules. Offer to come back once it's done.

## 2. Read before writing

Read `dayNN/src/lib.rs`, `dayNN/benches/aoc_bench.rs`, `dayNN/Cargo.toml`, and another day's bench file for house style. Work out:
- How input is parsed and stored (often a `LazyLock` over `include_str!("../input.txt")`).
- The function(s) that do the real work for each part. `part_one`/`part_two` usually `println!`, so they're the wrong thing to time — stdout is slow and noisy.
- Whether those functions take `&self` or `&mut self` (decides the bench pattern below).

## 3. Write the benchmarks

Benchmark each phase separately so the numbers say where time goes: `parse`, `part_one`, `part_two` (plus any obviously separate expensive step). Put them in one `c.benchmark_group("dayNN")`.

**API changes:** making functions, types, or the input const `pub` so the bench can call them is fine. Don't change logic, signatures beyond visibility, or add new solver code. Mention every visibility change to the user.

**Patterns:**
- Input: `static X: LazyLock<T> = LazyLock::new(|| ...)` in the bench so parsing isn't re-timed in the part benches.
- `&self` work: `b.iter(|| black_box(&*X).solve())`.
- `&mut self` work (state mutates, needs a fresh copy each time): `b.iter_batched_ref(|| X.clone(), |p| p.solve(), BatchSize::SmallInput)` — the clone happens outside the timed region.
- Wrap inputs in `std::hint::black_box` so the compiler can't constant-fold the work away. Return results from the closure rather than discarding them.

**Run:**
```sh
cargo test -p aoc_2026_dayNN                       # correctness first
cargo bench -p aoc_2026_dayNN --bench aoc_bench    # --bench matters
```
Without `--bench aoc_bench`, Criterion flags also get passed to the lib's test harness, which rejects them (e.g. `--quick` errors out). Filter output with `grep -E 'time:|change:'` to keep it short.

## 4. Performance review

Lead with the numbers, then explain them in terms of the input: check the input size (`wc -c dayNN/input.txt`, line count) and convert to rough per-element cost. A few hundred ns over ~1000 elements is ~1 cycle each — already near the floor, so say that instead of inventing problems. Don't call something slow without that context.

Then list optimization ideas **ranked by expected payoff**, each with *why* it helps. Typical AoC wins, roughly in order of impact:
1. **Algorithmic:** a closed-form or count-based computation instead of simulating/materializing; avoiding a redundant second pass; better complexity class.
2. **Data structures:** dense small key spaces (enums, digits, letters, grid coords) → fixed arrays instead of `HashMap`/`HashSet`; std's SipHash is deliberately slow. A faster hasher (FxHash) is a fallback that adds a dependency.
3. **Allocation:** rebuilding `Vec`s/`String`s in hot loops, cloning where a borrow works, `collect` followed by one iteration.
4. **Parsing:** `bytes()` instead of `chars()` for ASCII, avoiding per-line `String`s.
5. **Micro:** bounds checks, branchy inner loops — only worth mentioning once the above are exhausted.

Keep ideas as concepts and pointers ("index a `[u32; 6]` by `waypoint as usize`"), not rewritten solver code — the user implements them. Say how you'd expect each to show up in the benchmark (e.g. "part two should land near part one's time").

## 5. After the user changes the solution

When the user reports a change ("fixed it", "updated the bench"):
1. Re-read the changed code and bench.
2. Run tests, then the bench. Report the new times and Criterion's `change:` line (or before/after against numbers from earlier in the conversation).
3. Explain the result: what now dominates the runtime, and whether more is worth doing.
4. Check the bench still fits the code — e.g. if a function went from `&mut self` to `&self`, the `iter_batched_ref` clone is no longer needed.

If tests fail, help find the bug the rubber-duck way: point to the line and show a worked trace of expected vs actual, but let the user write the fix.

## Output format

Keep replies short. Use a table for timings:

| Benchmark | Time |
|---|---|
| `dayNN/parse` | … |
| `dayNN/part_one` | … |
| `dayNN/part_two` | … |

Then API changes made (if any), then the ranked ideas or the before/after explanation.
