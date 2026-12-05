use aoc_day03::*;
use criterion::{Criterion, criterion_group, criterion_main};
use std::{hint::black_box, sync::LazyLock};

fn day03_benchmark(c: &mut Criterion) {}

criterion_group!(benches, day03_benchmark);
criterion_main!(benches);
