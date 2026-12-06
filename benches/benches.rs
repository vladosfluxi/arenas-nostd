use arenas_nostd::{
    Arenas,
    arena::Arena,
};
use core::{
    hint::black_box,
    mem::{
        align_of,
        size_of,
    },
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

fn single_cap(n: usize, item_size: usize, item_align: usize) -> usize {
    let per_item = item_size.saturating_add(item_align.saturating_sub(1));
    n.saturating_mul(per_item)
        .saturating_add(item_align)
}

fn alloc_multi<T: Default>(n: usize, initial_cap: usize) {
    let arenas = Arenas::with_capacity(initial_cap);

    for _ in 0..n {
        let val: &mut T = arenas.alloc(black_box(T::default()));
        black_box(val);
    }
}

fn alloc_single<T: Default>(n: usize) {
    let cap = single_cap(n, size_of::<T>(), align_of::<T>());
    let arena = Arena::with_capacity(cap, None);

    for _ in 0..n {
        let val: &mut T = arena.alloc(black_box(T::default()));
        black_box(val);
    }
}

fn alloc_slice_multi<T: Default>(n: usize, slice_len: usize, initial_cap: usize) {
    let arenas = Arenas::with_capacity(initial_cap);

    for _ in 0..n {
        let slice: &mut [T] = arenas.alloc_slice::<T>(black_box(slice_len));
        for item in slice.iter_mut() {
            *item = black_box(T::default());
        }
        black_box(slice);
    }
}

fn alloc_slice_single<T: Default>(n: usize, slice_len: usize) {
    let per_slice = slice_len.saturating_mul(size_of::<T>());
    let cap = single_cap(n, per_slice, align_of::<T>());
    let arena = Arena::with_capacity(cap, None);

    for _ in 0..n {
        let slice: &mut [T] = arena.alloc_slice::<T>(black_box(slice_len));
        for item in slice.iter_mut() {
            *item = black_box(T::default());
        }
        black_box(slice);
    }
}

fn alloc_array_multi<T: Default, const N: usize>(n: usize, initial_cap: usize) {
    let arenas = Arenas::with_capacity(initial_cap);

    for _ in 0..n {
        let arr: &mut [T; N] = arenas.alloc(black_box(core::array::from_fn(|_| T::default())));
        black_box(arr);
    }
}

fn alloc_array_single<T: Default, const N: usize>(n: usize) {
    let cap = single_cap(n, size_of::<[T; N]>(), align_of::<[T; N]>());
    let arena = Arena::with_capacity(cap, None);

    for _ in 0..n {
        let arr: &mut [T; N] = arena.alloc(black_box(core::array::from_fn(|_| T::default())));
        black_box(arr);
    }
}

fn bench_lifecycle(c: &mut Criterion) {
    let mut group = c.benchmark_group("Lifecycle");
    group.sample_size(10);
    group.warm_up_time(Duration::from_millis(200));
    group.measurement_time(Duration::from_millis(400));

    group.throughput(Throughput::Elements(ALLOCATIONS as u64));
    group.bench_function("small_arenas_grow", |b| {
        b.iter(|| alloc_multi::<Small>(ALLOCATIONS, 64));
    });
    group.bench_function("big_arenas_grow", |b| {
        b.iter(|| alloc_multi::<Big>(ALLOCATIONS, 512));
    });
    group.bench_function("small_arena", |b| {
        b.iter(|| alloc_single::<Small>(ALLOCATIONS));
    });
    group.bench_function("big_arena", |b| {
        b.iter(|| alloc_single::<Big>(ALLOCATIONS));
    });

    let slice_elems = (ALLOCATIONS * SLICE_LEN) as u64;
    group.throughput(Throughput::Elements(slice_elems));
    group.bench_function("small_slice_arenas_grow", |b| {
        b.iter(|| alloc_slice_multi::<Small>(ALLOCATIONS, SLICE_LEN, 128));
    });
    group.bench_function("big_slice_arenas_grow", |b| {
        b.iter(|| alloc_slice_multi::<Big>(ALLOCATIONS, SLICE_LEN, 4096));
    });
    group.bench_function("small_slice_arena", |b| {
        b.iter(|| alloc_slice_single::<Small>(ALLOCATIONS, SLICE_LEN));
    });
    group.bench_function("big_slice_arena", |b| {
        b.iter(|| alloc_slice_single::<Big>(ALLOCATIONS, SLICE_LEN));
    });

    let array_elems = (ALLOCATIONS * ARRAY_LEN) as u64;
    group.throughput(Throughput::Elements(array_elems));
    group.bench_function("small_array_arenas_grow", |b| {
        b.iter(|| alloc_array_multi::<Small, ARRAY_LEN>(ALLOCATIONS, 128));
    });
    group.bench_function("big_array_arenas_grow", |b| {
        b.iter(|| alloc_array_multi::<Big, ARRAY_LEN>(ALLOCATIONS, 4096));
    });
    group.bench_function("small_array_arena", |b| {
        b.iter(|| alloc_array_single::<Small, ARRAY_LEN>(ALLOCATIONS));
    });
    group.bench_function("big_array_arena", |b| {
        b.iter(|| alloc_array_single::<Big, ARRAY_LEN>(ALLOCATIONS));
    });

    group.finish();
}

fn bench_single_alloc_prewarmed(c: &mut Criterion) {
    let mut group = c.benchmark_group("PrewarmedSingleAlloc");
    group.sample_size(10);
    group.warm_up_time(Duration::from_millis(200));
    group.measurement_time(Duration::from_millis(400));

    // `NumIterations(1)` avoids pre-allocating large batch queues in Criterion.
    group.throughput(Throughput::Elements(ALLOCATIONS as u64));
    group.bench_function("big_single_batch", |b| {
        let cap = single_cap(ALLOCATIONS, size_of::<Big>(), align_of::<Big>());
        b.iter_batched(
            || Arena::with_capacity(cap, None),
            |arena| {
                for _ in 0..ALLOCATIONS {
                    black_box(arena.alloc(black_box(Big::default())));
                }
            },
            BatchSize::NumIterations(1),
        );
    });

    group.finish();
}

criterion_group!(benches, bench_lifecycle, bench_single_alloc_prewarmed);
criterion_main!(benches);
