use aoc_day01::*;
use criterion::{Criterion, criterion_group, criterion_main};
use std::{hint::black_box, sync::LazyLock};

static INPUT_VALUES: LazyLock<Vec<u64>> = LazyLock::new(|| parse_input(INPUT_FILE));

fn v1_benchmark(c: &mut Criterion) {
    let values = INPUT_VALUES.as_ref();
    let mut group_v1 = c.benchmark_group("V1");

    group_v1.bench_function("get_most_common", |b| {
        b.iter(|| {
            let _most_common = get_most_common::<3>(black_box(&values));
        })
    });
    group_v1.bench_function("get_least_common", |b| {
        b.iter(|| {
            let _least_common = get_least_common::<3>(black_box(&values));
        })
    });

    group_v1.finish();
}

criterion_group!(benches, v1_benchmark);
criterion_main!(benches);
