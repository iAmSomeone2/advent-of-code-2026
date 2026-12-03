use aoc_day02::*;
use criterion::{Criterion, criterion_group, criterion_main};
use std::{hint::black_box, sync::LazyLock};

fn day02_benchmark(c: &mut Criterion) {}

criterion_group!(benches, day02_benchmark);
criterion_main!(benches);
