use criterion::{black_box, criterion_group, criterion_main, Criterion};
use another_game::{solve_conditional, solve_branchless};

fn bench_scenarios(c: &mut Criterion) {
    let size = 100_000;

    // Scenario 1: All evens. Both must scan everything, but branchless unrolled has no branches.
    let all_evens = vec![2u32; size];

    // Scenario 2: Early odd. Best case for conditional scan, which short-circuits at index 0.
    let mut early_odd = vec![2u32; size];
    early_odd[0] = 3;

    // Scenario 3: Late odd. Worst case for conditional scan, short-circuits at the last index.
    let mut late_odd = vec![2u32; size];
    late_odd[size - 1] = 3;

    let mut group = c.benchmark_group("Another Game Solvers");

    // Benchmark All Evens
    group.bench_function("Conditional/All Evens", |b| {
        b.iter(|| solve_conditional(black_box(&all_evens)))
    });
    group.bench_function("Branchless/All Evens", |b| {
        b.iter(|| solve_branchless(black_box(&all_evens)))
    });

    // Benchmark Early Odd
    group.bench_function("Conditional/Early Odd", |b| {
        b.iter(|| solve_conditional(black_box(&early_odd)))
    });
    group.bench_function("Branchless/Early Odd", |b| {
        b.iter(|| solve_branchless(black_box(&early_odd)))
    });

    // Benchmark Late Odd
    group.bench_function("Conditional/Late Odd", |b| {
        b.iter(|| solve_conditional(black_box(&late_odd)))
    });
    group.bench_function("Branchless/Late Odd", |b| {
        b.iter(|| solve_branchless(black_box(&late_odd)))
    });

    group.finish();
}

criterion_group!(benches, bench_scenarios);
criterion_main!(benches);
