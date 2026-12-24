use arenas_nostd::Arenas;
use core::{
    alloc::Layout,
    cell::Cell,
    hint::black_box,
};
use criterion::{
    criterion_group,
    criterion_main,
    BatchSize,
    BenchmarkId,
    Criterion,
    Throughput,
};

#[repr(align(64))]
#[derive(Clone, Copy)]
struct CacheLine(u64, u64, u64, u64);

fn bench_reset_reuse(c: &mut Criterion) {
    let mut group = c.benchmark_group("ArenasResetReuse");

    for count in [64_usize, 1_024, 16_384] {
        group.throughput(Throughput::Elements(count as u64));

        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &n| {
            let mut arenas = Arenas::with_capacity(n * 8);
            for i in 0..n {
                *arenas.alloc(i as u64) = i as u64;
            }

            b.iter(|| {
                arenas.reset();
                for i in 0..n {
                    let slot = arenas.alloc(i as u64);
                    *slot = black_box(i as u64);
                    black_box(&*slot);
                }
            });
        });
    }

    group.finish();
}

fn bench_slice_copy_vs_clone(c: &mut Criterion) {
    let mut group = c.benchmark_group("ArenasSliceCopyVsClone");

    for len in [8_usize, 256, 4_096] {
        let src_copy: Vec<u64> = (0..len as u64).collect();
        let src_clone: Vec<Cell<u64>> = (0..len as u64)
            .map(Cell::new)
            .collect();
        group.throughput(Throughput::Bytes((len * size_of::<u64>()) as u64));

        group.bench_with_input(BenchmarkId::new("copy", len), &src_copy, |b, src| {
            let mut arenas = Arenas::with_capacity(src.len() * size_of::<u64>() * 2);
            b.iter(|| {
                arenas.reset();
                let dst = arenas.alloc_slice_copy(black_box(src));
                black_box(dst.as_ptr());
            });
        });

        group.bench_with_input(BenchmarkId::new("clone", len), &src_clone, |b, src| {
            let mut arenas = Arenas::with_capacity(src.len() * size_of::<Cell<u64>>() * 2);
            b.iter(|| {
                arenas.reset();
                let dst = arenas.alloc_slice_clone(black_box(src));
                black_box(dst.as_ptr());
            });
        });
    }

    group.finish();
}

fn bench_alignment_churn(c: &mut Criterion) {
    let mut group = c.benchmark_group("ArenasAlignmentChurn");
    let layout_1 = Layout::from_size_align(1, 1).unwrap();
    let iters = 4_096_usize;

    group.bench_function("1b_then_64b", |b| {
        let mut arenas = Arenas::with_capacity(iters * 128);
        b.iter(|| {
            arenas.reset();
            for i in 0..iters {
                let _pad = arenas.alloc_layout(layout_1);
                let slot = arenas.alloc(CacheLine(i as u64, 1, 2, 3));
                black_box(slot as *const _);
            }
        });
    });

    group.finish();
}

fn bench_multi_chunk_scan(c: &mut Criterion) {
    let mut group = c.benchmark_group("ArenasMultiChunkScan");
    let layout_512 = Layout::from_size_align(512, 1).unwrap();
    let layout_1024 = Layout::from_size_align(1024, 1).unwrap();

    group.bench_function("8_chunks_mixed", |b| {
        b.iter_batched(
            || {
                let arenas = Arenas::with_capacity(512);
                for _ in 0..7 {
                    let _ = arenas.alloc_layout(layout_512);
                }
                arenas
            },
            |arenas| {
                for i in 0..256_u64 {
                    let ptr = if i % 16 == 0 {
                        arenas
                            .alloc_layout(layout_1024)
                            .as_ptr()
                    } else {
                        (arenas.alloc(i) as *mut u64).cast::<u8>()
                    };
                    black_box(ptr);
                }
                black_box(arenas.chunk_count());
            },
            BatchSize::SmallInput,
        );
    });

    group.finish();
}

fn bench_oversized_alloc(c: &mut Criterion) {
    let mut group = c.benchmark_group("ArenasOversizedAlloc");

    for bytes in [64_usize * 1024, 1024 * 1024] {
        group.throughput(Throughput::Bytes(bytes as u64));
        let layout = Layout::from_size_align(bytes, 1).unwrap();

        group.bench_with_input(BenchmarkId::from_parameter(bytes), &layout, |b, &layout| {
            b.iter(|| {
                let arenas = Arenas::with_capacity(256);
                let buf = arenas
                    .alloc_layout(layout)
                    .as_ptr();
                unsafe { *buf = 1 };
                black_box(buf);
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_reset_reuse,
    bench_slice_copy_vs_clone,
    bench_alignment_churn,
    bench_multi_chunk_scan,
    bench_oversized_alloc,
);
criterion_main!(benches);
