use arenas_nostd::{
    Arenas,
    arena::Arena,
};
use core::{
    alloc::Layout,
    cell::Cell,
    ptr::NonNull,
};
use std::alloc::{
    alloc,
    handle_alloc_error,
};

use std::mem;

#[derive(Debug, PartialEq, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(align(64))]
#[derive(Debug, PartialEq, Clone, Copy)]
struct AlignedBlock([u8; 24]);

#[repr(align(64))]
#[derive(Debug, PartialEq, Clone, Copy)]
struct AlignedItem(u64);

#[test]
fn test_new_sets_current_and_doubles_capacity() {
    let base = Arena::new(None);
    let expected_next_cap = base.get_capacity() * 2;
    drop(base);

    let arenas = Arenas::new();
    let current_ptr = arenas
        .current
        .get();
    assert_ne!(current_ptr.as_ptr(), core::ptr::null_mut());
    assert_eq!(
        arenas
            .next_cap
            .get(),
        expected_next_cap
    );

    let stored_cap = unsafe {
        current_ptr
            .as_ref()
            .get_capacity()
    };
    assert_eq!(
        arenas
            .next_cap
            .get(),
        stored_cap * 2
    );
}

#[test]
fn test_with_capacity_sets_current_and_next_cap() {
    let cap = 512;
    let base = Arena::with_capacity(cap, None);
    let expected_next_cap = base.get_capacity() * 2;
    drop(base);

    let arenas = Arenas::with_capacity(cap);
    assert_ne!(
        arenas
            .current
            .get()
            .as_ptr(),
        core::ptr::null_mut()
    );
    assert_eq!(
        arenas
            .next_cap
            .get(),
        expected_next_cap
    );
}

#[test]
fn test_with_layout_sets_current_and_next_cap() {
    let chunk_layout = Layout::from_size_align(1024, 16).unwrap();
    let base = Arena::with_layout(chunk_layout, None);
    let expected_next_cap = base.get_capacity() * 2;
    drop(base);

    let arenas = Arenas::with_layout(chunk_layout);
    assert_ne!(
        arenas
            .current
            .get()
            .as_ptr(),
        core::ptr::null_mut()
    );
    assert_eq!(
        arenas
            .next_cap
            .get(),
        expected_next_cap
    );
}

#[test]
fn test_current_points_to_distinct_heap_allocation() {
    let arenas = Arenas::new();
    let chunk_ptr = arenas
        .current
        .get()
        .as_ptr();
    let stack_addr = &arenas as *const _ as usize;

    assert_ne!(chunk_ptr as usize, stack_addr);
}

#[test]
fn test_drop_single_chunk() {
    let arenas = Arenas::new();
    drop(arenas);
}

#[test]
fn test_drop_linked_chain_of_chunks() {
    let first = Arenas::with_capacity(128);
    let first_chunk = first
        .current
        .get();
    let second = Arena::with_capacity(256, Some(first_chunk));

    let second_layout = Layout::new::<Arena>();
    let second_raw = unsafe { alloc(second_layout) };
    let second_ptr = NonNull::new(second_raw.cast::<Arena>())
        .unwrap_or_else(|| handle_alloc_error(second_layout));
    unsafe {
        second_ptr
            .as_ptr()
            .write(second);
    }

    let third = Arena::with_capacity(512, Some(second_ptr));
    let third_layout = Layout::new::<Arena>();
    let third_raw = unsafe { alloc(third_layout) };
    let third_ptr =
        NonNull::new(third_raw.cast::<Arena>()).unwrap_or_else(|| handle_alloc_error(third_layout));
    unsafe {
        third_ptr
            .as_ptr()
            .write(third);
    }

    core::mem::forget(first);
    let chain = Arenas {
        first: Cell::new(first_chunk),
        current: Cell::new(third_ptr),
        next_cap: Cell::new(1024_usize),
    };

    drop(chain);
}

#[test]
fn test_multiple_controllers_have_distinct_allocations() {
    let controllers: Vec<Arenas> = (0..8)
        .map(|i| Arenas::with_capacity(64 * (i + 1)))
        .collect();
    let ptrs: Vec<usize> = controllers
        .iter()
        .map(|a| {
            a.current
                .get()
                .as_ptr() as usize
        })
        .collect();

    for i in 0..ptrs.len() {
        for j in (i + 1)..ptrs.len() {
            assert_ne!(ptrs[i], ptrs[j]);
        }
    }

    drop(controllers);
}

#[test]
fn test_alloc_primitives_and_mutate() {
    let arenas = Arenas::new();
    let n: &mut i32 = arenas.alloc(10_i32);
    assert_eq!(*n, 10);

    *n = 25;
    assert_eq!(*n, 25);
}

#[test]
fn test_alloc_struct_and_compare() {
    let arenas = Arenas::new();
    let p1: &mut Point = arenas.alloc(Point {
        x: 1,
        y: 2,
    });
    let p2: &mut Point = arenas.alloc(Point {
        x: -5,
        y: 12,
    });

    assert_eq!(
        *p1,
        Point {
            x: 1,
            y: 2
        }
    );
    assert_eq!(
        *p2,
        Point {
            x: -5,
            y: 12
        }
    );

    p2.x = 7;
    assert_eq!(
        *p2,
        Point {
            x: 7,
            y: 12
        }
    );
}

#[test]
fn test_alloc_grows_across_chunks() {
    let arenas = Arenas::with_capacity(core::mem::size_of::<Point>());
    let initial_ptr = arenas
        .current
        .get();

    let first = arenas.alloc(Point {
        x: 1,
        y: 1,
    });
    let second = arenas.alloc(Point {
        x: 2,
        y: 2,
    });
    let third = arenas.alloc(Point {
        x: 3,
        y: 3,
    });

    assert_eq!(
        *first,
        Point {
            x: 1,
            y: 1
        }
    );
    assert_eq!(
        *second,
        Point {
            x: 2,
            y: 2
        }
    );
    assert_eq!(
        *third,
        Point {
            x: 3,
            y: 3
        }
    );
    assert_ne!(
        arenas
            .current
            .get(),
        initial_ptr
    );
}

#[test]
fn test_alloc_slice_init_and_mutate() {
    let arenas = Arenas::with_capacity(128);
    let slice: &mut [i32] = arenas.alloc_slice::<i32>(4);
    assert_eq!(slice.len(), 4);

    for (i, slot) in slice
        .iter_mut()
        .enumerate()
    {
        *slot = (i as i32 + 1) * 10;
    }

    assert_eq!(slice, &[10, 20, 30, 40]);
    slice[1] = -99;
    assert_eq!(slice[1], -99);
}

#[test]
fn test_alloc_slice_structs_init() {
    let arenas = Arenas::new();
    let slice: &mut [Point] = arenas.alloc_slice::<Point>(3);
    assert_eq!(slice.len(), 3);

    for (i, slot) in slice
        .iter_mut()
        .enumerate()
    {
        let v = i as i32;
        *slot = Point {
            x: v,
            y: v * 2,
        };
    }

    assert_eq!(
        slice,
        &[
            Point {
                x: 0,
                y: 0
            },
            Point {
                x: 1,
                y: 2
            },
            Point {
                x: 2,
                y: 4
            },
        ]
    );
}

#[test]
fn test_alloc_slice_zero_len() {
    let arenas = Arenas::with_capacity(64);
    let slice: &mut [Point] = arenas.alloc_slice::<Point>(0);

    assert!(slice.is_empty());
    assert_eq!(slice.len(), 0);
}

#[test]
fn test_alloc_slice_alignment_after_unaligned_alloc() {
    let arenas = Arenas::with_capacity(128);
    let _byte = arenas.alloc(7_u8);

    let slice: &mut [AlignedBlock] = arenas.alloc_slice::<AlignedBlock>(2);
    assert_eq!(slice.len(), 2);
    assert_eq!((slice.as_ptr() as usize) % core::mem::align_of::<AlignedBlock>(), 0);

    slice[0] = AlignedBlock([1; 24]);
    slice[1] = AlignedBlock([2; 24]);
    assert_eq!(slice[0], AlignedBlock([1; 24]));
    assert_eq!(slice[1], AlignedBlock([2; 24]));
}

#[test]
fn test_alloc_slice_grows_across_chunks() {
    let arenas = Arenas::with_capacity(32);
    let initial_ptr = arenas
        .current
        .get();

    for i in 0..32_i32 {
        let slice: &mut [i32] = arenas.alloc_slice::<i32>(16);
        assert_eq!(slice.len(), 16);

        for (j, slot) in slice
            .iter_mut()
            .enumerate()
        {
            *slot = i * 100 + j as i32;
        }

        assert_eq!(slice[0], i * 100);
        assert_eq!(slice[15], i * 100 + 15);
    }

    assert_ne!(
        arenas
            .current
            .get(),
        initial_ptr
    );
}

#[test]
fn test_alloc_array_primitives_and_mutate() {
    let arenas = Arenas::with_capacity(128);
    let arr: &mut [i32; 4] = arenas.alloc([10, 20, 30, 40]);

    assert_eq!(*arr, [10, 20, 30, 40]);
    arr[0] = -5;
    arr[2] = 77;
    assert_eq!(*arr, [-5, 20, 77, 40]);
}

#[test]
fn test_alloc_array_structs() {
    let arenas = Arenas::new();
    let arr: &mut [Point; 2] = arenas.alloc([
        Point {
            x: 1,
            y: 2,
        },
        Point {
            x: 3,
            y: 4,
        },
    ]);

    assert_eq!(
        arr[0],
        Point {
            x: 1,
            y: 2
        }
    );
    assert_eq!(
        arr[1],
        Point {
            x: 3,
            y: 4
        }
    );

    arr[1].x = 9;
    assert_eq!(
        arr[1],
        Point {
            x: 9,
            y: 4
        }
    );
}

#[test]
fn test_alloc_zero_sized_array() {
    let arenas = Arenas::with_capacity(64);
    let empty: &mut [Point; 0] = arenas.alloc([]);

    assert_eq!(empty.len(), 0);
}

#[test]
fn test_alloc_array_alignment_after_unaligned_alloc() {
    let arenas = Arenas::with_capacity(256);
    let _byte = arenas.alloc(7_u8);

    let arr: &mut [AlignedItem; 3] = arenas.alloc([AlignedItem(1), AlignedItem(2), AlignedItem(3)]);

    assert_eq!((arr.as_ptr() as usize) % core::mem::align_of::<AlignedItem>(), 0);
    assert_eq!(*arr, [AlignedItem(1), AlignedItem(2), AlignedItem(3)]);
}

#[test]
fn test_alloc_array_grows_across_chunks() {
    let arenas = Arenas::with_capacity(32);
    let initial_ptr = arenas
        .current
        .get();

    for i in 0..20_i32 {
        let base = i * 4;
        let arr: &mut [i32; 4] = arenas.alloc([base, base + 1, base + 2, base + 3]);
        assert_eq!(*arr, [base, base + 1, base + 2, base + 3]);
    }

    assert_ne!(
        arenas
            .current
            .get(),
        initial_ptr
    );
}

#[test]
fn test_post_reset_rewinds_current_to_first() {
    let mut arenas = Arenas::with_capacity(32);
    let first_ptr = arenas
        .first
        .get();

    for i in 0..20_i32 {
        let _ = arenas.alloc([i, i + 1, i + 2, i + 3]);
    }

    assert_ne!(
        arenas
            .current
            .get(),
        first_ptr
    );

    arenas.reset();
    assert_eq!(
        arenas
            .current
            .get(),
        first_ptr
    );
}

#[test]
fn test_post_reset_reuses_existing_chunks_without_growing() {
    let mut arenas = Arenas::with_capacity(32);

    for i in 0..20_i32 {
        let _ = arenas.alloc([i, i + 1, i + 2, i + 3]);
    }

    arenas.reset();
    let ptr_after_reset = arenas
        .current
        .get();

    let n: &mut i32 = arenas.alloc(10_i32);
    assert_eq!(*n, 10);
    *n = 25;
    assert_eq!(*n, 25);

    let p1: &mut Point = arenas.alloc(Point {
        x: 1,
        y: 2,
    });
    let p2: &mut Point = arenas.alloc(Point {
        x: -5,
        y: 12,
    });
    assert_eq!(
        *p1,
        Point {
            x: 1,
            y: 2
        }
    );
    assert_eq!(
        *p2,
        Point {
            x: -5,
            y: 12
        }
    );

    assert_eq!(
        arenas
            .current
            .get(),
        ptr_after_reset
    );
}

#[test]
fn test_post_reset_slice_and_alignment() {
    let mut arenas = Arenas::with_capacity(256);

    for i in 0..16_i32 {
        let _ = arenas.alloc([i, i + 1, i + 2, i + 3]);
    }

    arenas.reset();

    let _byte = arenas.alloc(7_u8);
    let slice: &mut [i32] = arenas.alloc_slice::<i32>(4);
    assert_eq!(slice.len(), 4);

    for (i, slot) in slice
        .iter_mut()
        .enumerate()
    {
        *slot = (i as i32 + 1) * 10;
    }
    assert_eq!(slice, &[10, 20, 30, 40]);

    let block_slice: &mut [AlignedBlock] = arenas.alloc_slice::<AlignedBlock>(2);
    assert_eq!(block_slice.len(), 2);
    assert_eq!((block_slice.as_ptr() as usize) % core::mem::align_of::<AlignedBlock>(), 0);
    block_slice[0] = AlignedBlock([1; 24]);
    block_slice[1] = AlignedBlock([2; 24]);
    assert_eq!(block_slice[0], AlignedBlock([1; 24]));
    assert_eq!(block_slice[1], AlignedBlock([2; 24]));

    let arr: &mut [AlignedItem; 2] = arenas.alloc([AlignedItem(10), AlignedItem(20)]);
    assert_eq!((arr.as_ptr() as usize) % core::mem::align_of::<AlignedItem>(), 0);
    assert_eq!(*arr, [AlignedItem(10), AlignedItem(20)]);
}

#[test]
fn test_post_reset_grows_across_chunks_again() {
    let mut arenas = Arenas::with_capacity(32);

    for i in 0..20_i32 {
        let base = i * 4;
        let arr: &mut [i32; 4] = arenas.alloc([base, base + 1, base + 2, base + 3]);
        assert_eq!(*arr, [base, base + 1, base + 2, base + 3]);
    }

    arenas.reset();
    let initial_ptr = arenas
        .current
        .get();

    for i in 0..20_i32 {
        let base = i * 4 + 100;
        let arr: &mut [i32; 4] = arenas.alloc([base, base + 1, base + 2, base + 3]);
        assert_eq!(*arr, [base, base + 1, base + 2, base + 3]);
    }

    assert_ne!(
        arenas
            .current
            .get(),
        initial_ptr
    );
}

#[test]
fn test_alloc_layout_basic_size_and_write() {
    let arena = Arena::with_capacity(256, None);
    let layout = Layout::from_size_align(16, 1).unwrap();

    let buf: &mut [u8] = arena.alloc_layout(layout);
    assert_eq!(buf.len(), 16);

    for (i, b) in buf
        .iter_mut()
        .enumerate()
    {
        *b = i as u8;
    }
    for (i, b) in buf
        .iter()
        .enumerate()
    {
        assert_eq!(*b, i as u8);
    }
}

#[test]
fn test_alloc_layout_respects_alignment() {
    let arena = Arena::with_capacity(1024, None);

    for align in [1_usize, 2, 4, 8, 16, 32, 64] {
        let _skew = arena.alloc(1_u8);
        let layout = Layout::from_size_align(24, align).unwrap();
        let buf = arena.alloc_layout(layout);

        assert_eq!(buf.len(), 24);
        assert_eq!((buf.as_ptr() as usize) % align, 0, "align {align}");
    }
}

#[test]
fn test_alloc_layout_zero_size() {
    let arena = Arena::with_capacity(64, None);
    let layout = Layout::from_size_align(0, 8).unwrap();

    let buf = arena.alloc_layout(layout);
    assert!(buf.is_empty());
}

#[test]
fn test_alloc_layout_exact_fit_uses_all_capacity() {
    let arena = Arena::with_capacity(8, None);
    let layout = Layout::from_size_align(8, 8).unwrap();

    assert!(arena.can_fit(layout.size(), layout.align()));
    let buf = arena.alloc_layout(layout);
    assert_eq!(buf.len(), 8);

    assert_eq!(arena.allocated_bytes(), 8);
    assert_eq!(arena.remaining_capacity(), 0);
}

#[test]
fn test_alloc_layout_updates_accounting() {
    let arena = Arena::with_capacity(128, None);
    let before = arena.remaining_capacity();

    let _ = arena.alloc_layout(Layout::from_size_align(32, 4).unwrap());

    assert!(arena.allocated_bytes() >= 32);
    assert_eq!(arena.allocated_bytes() + arena.remaining_capacity(), before);
}

#[test]
fn test_alloc_layout_allocations_do_not_overlap() {
    let arena = Arena::with_capacity(256, None);

    let a = arena.alloc_layout(Layout::from_size_align(16, 8).unwrap());
    let b = arena.alloc_layout(Layout::from_size_align(16, 8).unwrap());
    let c = arena.alloc_layout(Layout::from_size_align(16, 8).unwrap());

    a.fill(0xAA);
    b.fill(0xBB);
    c.fill(0xCC);

    assert!(
        a.iter()
            .all(|&x| x == 0xAA)
    );
    assert!(
        b.iter()
            .all(|&x| x == 0xBB)
    );
    assert!(
        c.iter()
            .all(|&x| x == 0xCC)
    );

    let (pa, pb, pc) = (a.as_ptr() as usize, b.as_ptr() as usize, c.as_ptr() as usize);
    assert!(pa + 16 <= pb);
    assert!(pb + 16 <= pc);
}

#[test]
fn test_alloc_layout_interleaved_with_typed_alloc() {
    let arena = Arena::with_capacity(512, None);

    let x = arena.alloc(0xDEAD_BEEF_u32);
    let raw = arena.alloc_layout(Layout::from_size_align(8, 8).unwrap());
    let y = arena.alloc(77_u64);

    raw.fill(0x11);

    assert_eq!(*x, 0xDEAD_BEEF);
    assert_eq!(*y, 77);
    assert!(
        raw.iter()
            .all(|&b| b == 0x11)
    );
}

#[test]
fn test_alloc_layout_high_alignment_64() {
    let arena = Arena::with_capacity(512, None);
    let _skew = arena.alloc(1_u8);

    let layout = Layout::from_size_align(64, 64).unwrap();
    let buf = arena.alloc_layout(layout);

    assert_eq!(buf.len(), 64);
    assert_eq!((buf.as_ptr() as usize) % 64, 0);
}

#[test]
fn test_alloc_layout_after_reset_reuses_memory() {
    let mut arena = Arena::with_capacity(64, None);
    let layout = Layout::from_size_align(32, 8).unwrap();

    let first_ptr = arena
        .alloc_layout(layout)
        .as_ptr() as usize;
    arena.reset();
    let second = arena.alloc_layout(layout);

    assert_eq!(second.len(), 32);
    assert_eq!(second.as_ptr() as usize, first_ptr);
}

#[test]
fn test_alloc_layout_can_fit_agrees() {
    let arena = Arena::with_capacity(16, None);
    let layout = Layout::from_size_align(16, 1).unwrap();
    assert!(arena.can_fit(layout.size(), layout.align()));

    let _ = arena.alloc_layout(layout);
    assert!(!arena.can_fit(1, 1));
}

#[test]
fn initial_state_has_expected_capacity_and_zero_allocated() {
    let arenas = Arenas::with_capacity(1024);

    assert_eq!(arenas.allocated_bytes(), 0);
    assert!(arenas.total_capacity() >= 1024);
}

#[test]
fn allocated_bytes_tracks_allocations_and_alignment_padding() {
    let arenas = Arenas::with_capacity(256);

    let _a: &mut u8 = arenas.alloc(1_u8);
    let after_u8 = arenas.allocated_bytes();
    assert!(after_u8 >= 1);

    // If `u64` requires alignment padding after `u8`, `allocated_bytes`
    // should reflect at least the byte size plus any alignment gap.
    let _b: &mut u64 = arenas.alloc(42_u64);
    let after_u64 = arenas.allocated_bytes();
    assert!(after_u64 >= after_u8 + mem::size_of::<u64>());
}

#[test]
fn total_capacity_grows_when_spilling_into_new_chunk() {
    let arenas = Arenas::with_capacity(64);
    let initial_cap = arenas.total_capacity();

    // Force allocation beyond the first chunk so a second chunk is added.
    let _large: &mut [u8] = arenas.alloc_slice::<u8>(512);

    assert!(arenas.chunk_count() >= 2);
    assert!(arenas.total_capacity() > initial_cap);
    assert!(arenas.allocated_bytes() >= 512);
    assert!(arenas.allocated_bytes() <= arenas.total_capacity());
}

#[test]
fn reset_clears_allocated_bytes_while_retaining_total_capacity() {
    let mut arenas = Arenas::with_capacity(128);

    let _s: &mut [u64] = arenas.alloc_slice::<u64>(64);
    let cap_before_reset = arenas.total_capacity();
    assert!(arenas.allocated_bytes() > 0);

    arenas.reset();

    assert_eq!(arenas.allocated_bytes(), 0);
    assert_eq!(arenas.total_capacity(), cap_before_reset);
}
#[test]
fn alloc_slice_copy_copies_elements_and_returns_independent_slice() {
    let arenas = Arenas::with_capacity(256);
    let src = [10_u32, 20, 30, 40];

    let dst = arenas.alloc_slice_copy(&src);
    assert_eq!(dst, &src);

    // Mutating the arena slice should not affect the original source slice.
    dst[0] = 999;
    assert_eq!(src[0], 10);
    assert_eq!(dst[0], 999);
}

#[test]
fn alloc_slice_copy_empty_slice() {
    let arenas = Arenas::with_capacity(128);
    let empty: &[i64] = &[];

    let dst = arenas.alloc_slice_copy(empty);
    assert_eq!(dst.len(), 0);
    assert!(dst.is_empty());
}

#[test]
fn alloc_slice_copy_spills_to_new_chunk_when_needed() {
    let arenas = Arenas::with_capacity(64);
    let initial_chunks = arenas.chunk_count();
    let initial_cap = arenas.total_capacity();

    let large: Vec<u64> = (0..64).collect();
    let copied = arenas.alloc_slice_copy(&large);

    assert_eq!(copied, large.as_slice());
    assert!(arenas.chunk_count() > initial_chunks);
    assert!(arenas.total_capacity() > initial_cap);
}

#[test]
fn alloc_slice_copy_works_after_reset() {
    let mut arenas = Arenas::with_capacity(256);
    let first_src = [1_u16, 2, 3, 4];
    let _first_dst = arenas.alloc_slice_copy(&first_src);

    arenas.reset();

    let second_src = [5_u16, 6, 7, 8];
    let second_dst = arenas.alloc_slice_copy(&second_src);
    assert_eq!(second_dst, &second_src);
}
