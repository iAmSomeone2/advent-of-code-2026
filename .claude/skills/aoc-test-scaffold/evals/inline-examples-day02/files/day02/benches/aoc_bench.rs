use aoc_day02::*;
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::{hint::black_box, str::FromStr, sync::LazyLock};

static PROGRAM: LazyLock<RobotProgram> =
    LazyLock::new(|| RobotProgram::from_str(INPUT_TEXT).unwrap());

fn day02_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("day02");

    group.bench_function("parse", |b| {
        b.iter(|| RobotProgram::from_str(black_box(INPUT_TEXT)).unwrap())
    });
    group.bench_function("part_one", |b| {
        b.iter_batched_ref(|| PROGRAM.clone(), |p| p.exec(), BatchSize::SmallInput)
    });
    group.bench_function("part_two", |b| {
        b.iter_batched_ref(
            || PROGRAM.clone(),
            |p| p.optimal_distance(),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

criterion_group!(benches, day02_benchmark);
criterion_main!(benches);
