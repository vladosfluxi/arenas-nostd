use arenas_nostd::Arenas;
use core::{
    hint::black_box,
    time::Duration,
};
use criterion::*;

#[derive(Default, Clone, Copy)]
#[allow(dead_code)]
struct Small(u8);

#[derive(Default, Clone, Copy)]
#[allow(dead_code)]
struct Big([usize; 30]);

const ALLOCATIONS: usize = 256;
const SLICE_LEN: usize = 8;
const ARRAY_LEN: usize = 8;

fn alloc_values<T: Default>(n: usize, initial_cap: usize) {
    let arenas = Arenas::with_capacity(initial_cap);

    for _ in 0..n {
        let val: &mut T = arenas.alloc(black_box(T::default()));
        black_box(val);
    }
}

fn alloc_slices<T: Default>(n: usize, slice_len: usize, initial_cap: usize) {
    let arenas = Arenas::with_capacity(initial_cap);

    for _ in 0..n {
        let slice: &mut [T] = arenas.alloc_slice::<T>(black_box(slice_len));
        for item in slice.iter_mut() {
            *item = black_box(T::default());
        }
        black_box(slice);
    }
}

fn alloc_arrays<T: Default, const N: usize>(n: usize, initial_cap: usize) {
    let arenas = Arenas::with_capacity(initial_cap);

    for _ in 0..n {
        let arr: &mut [T; N] = arenas.alloc(black_box(core::array::from_fn(|_| T::default())));
        black_box(arr);
    }
}

fn bench_arenas_lifecycle(c: &mut Criterion) {
    let mut group = c.benchmark_group("ArenasLifecycle");
    group.sample_size(10);
    group.warm_up_time(Duration::from_millis(200));
    group.measurement_time(Duration::from_millis(400));

    group.throughput(Throughput::Elements(ALLOCATIONS as u64));
    group.bench_function("small_grow", |b| {
        b.iter(|| alloc_values::<Small>(ALLOCATIONS, 64));
    });
    group.bench_function("big_grow", |b| {
        b.iter(|| alloc_values::<Big>(ALLOCATIONS, 512));
    });

    let slice_elems = (ALLOCATIONS * SLICE_LEN) as u64;
    group.throughput(Throughput::Elements(slice_elems));
    group.bench_function("small_slice_grow", |b| {
        b.iter(|| alloc_slices::<Small>(ALLOCATIONS, SLICE_LEN, 128));
    });
    group.bench_function("big_slice_grow", |b| {
        b.iter(|| alloc_slices::<Big>(ALLOCATIONS, SLICE_LEN, 4096));
    });

    let array_elems = (ALLOCATIONS * ARRAY_LEN) as u64;
    group.throughput(Throughput::Elements(array_elems));
    group.bench_function("small_array_grow", |b| {
        b.iter(|| alloc_arrays::<Small, ARRAY_LEN>(ALLOCATIONS, 128));
    });
    group.bench_function("big_array_grow", |b| {
        b.iter(|| alloc_arrays::<Big, ARRAY_LEN>(ALLOCATIONS, 4096));
    });

    group.finish();
}

fn bench_prewarmed_arenas(c: &mut Criterion) {
    let mut group = c.benchmark_group("PrewarmedArenas");
    group.sample_size(10);
    group.warm_up_time(Duration::from_millis(200));
    group.measurement_time(Duration::from_millis(400));

    group.throughput(Throughput::Elements(ALLOCATIONS as u64));
    group.bench_function("big_batch", |b| {
        let cap = ALLOCATIONS * core::mem::size_of::<Big>();
        b.iter_batched(
            || Arenas::with_capacity(cap),
            |arenas| {
                for _ in 0..ALLOCATIONS {
                    black_box(arenas.alloc(black_box(Big::default())));
                }
            },
            BatchSize::NumIterations(1),
        );
    });

    group.finish();
}

criterion_group!(benches, bench_arenas_lifecycle, bench_prewarmed_arenas);
criterion_main!(benches);
