use criterion::{black_box, criterion_group, criterion_main, Criterion};
use grig_core::api::hash::grig_hash;
use grig_core::v2::{grig_v2_candidate, V2Params};
use std::time::Duration; // <-- Added to configure the time

fn bench_grig_hash(c: &mut Criterion) {
    let password = b"password123";
    let salt = b"salty";

    let mut group = c.benchmark_group("grig_hash_group");

    group.sample_size(50);
    group.measurement_time(Duration::from_secs(10));

    group.bench_function(
        "grig_hash (default: 4096 blocks, 6 rounds, 6 parents)",
        |b| b.iter(|| grig_hash(black_box(password), black_box(salt))),
    );

    group.finish();
}

fn bench_v2_candidate(c: &mut Criterion) {
    let password = b"password123";
    let salt = b"salty";
    let small = V2Params::new(1024, 1, 2);
    let medium = V2Params::new(4096, 6, 6);

    let mut group = c.benchmark_group("grig_v2_candidate");
    group.sample_size(50);
    group.measurement_time(Duration::from_secs(10));
    group.bench_function("1024 blocks, 1 round, 2 parents", |b| {
        b.iter(|| grig_v2_candidate(black_box(password), black_box(salt), black_box(small)))
    });
    group.bench_function("4096 blocks, 6 rounds, 6 parents", |b| {
        b.iter(|| grig_v2_candidate(black_box(password), black_box(salt), black_box(medium)))
    });
    group.finish();
}

criterion_group!(benches, bench_grig_hash, bench_v2_candidate);
criterion_main!(benches);
