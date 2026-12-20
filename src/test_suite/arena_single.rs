use crate::{
    Arena,
    Arenas,
};
use core::{
    alloc::Layout,
    mem::{
        align_of,
        size_of,
    },
    ptr::NonNull,
    slice,
};

use core_alloc::vec::Vec;

use super::common::*;

unsafe fn read_val<T: Copy>(ptr: NonNull<T>) -> T {
    unsafe {
        ptr.as_ptr()
            .read()
    }
}

unsafe fn slice_from_nonnull<'a, T>(ptr: NonNull<T>, len: usize) -> &'a [T] {
    unsafe { slice::from_raw_parts(ptr.as_ptr(), len) }
}

unsafe fn slice_from_nonnull_mut<'a, T>(ptr: NonNull<T>, len: usize) -> &'a mut [T] {
    unsafe { slice::from_raw_parts_mut(ptr.as_ptr(), len) }
}

#[test]
fn test_init() {
    let arena = Arena::new(None);
    let val: NonNull<u32> = arena.alloc(1_u32);
    unsafe { assert_eq!(read_val(val), 1) };
}

#[test]
fn test_array_alloc() {
    let arena = Arena::new(None);
    let arr: NonNull<[i32; 4]> = arena.alloc([1, 2, 3, 4]);
    unsafe { assert_eq!(&*arr.as_ptr(), &[1, 2, 3, 4]) };
}

#[test]
fn test_with_cap() {
    let arena = Arena::with_capacity(10 * 1024, None);
    let val: NonNull<u64> = arena.alloc(7_u64);
    unsafe { assert_eq!(read_val(val), 7) };
}

#[test]
fn test_default_new() {
    let arena = Arena::new(None);
    let num: NonNull<i32> = arena.alloc(42_i32);
    unsafe {
        assert_eq!(read_val(num), 42);
        num.as_ptr()
            .write(100);
        assert_eq!(read_val(num), 100);
    }
}

#[test]
fn test_array_allocation() {
    let arena = Arena::new(None);
    let arr: NonNull<[i32; 5]> = arena.alloc([1, 2, 3, 3, 4]);
    unsafe { assert_eq!((*arr.as_ptr())[1], 2) };
}

#[test]
fn test_multiple_types_and_alignment() {
    let arena = Arena::with_capacity(1024, None);

    let _k = arena.alloc([1, 2, 3, 4, 5]);
    let b: NonNull<u8> = arena.alloc(255_u8);
    let i: NonNull<u64> = arena.alloc(123456_u64);
    let f: NonNull<f32> = arena.alloc(3.14159_f32);
    let s: NonNull<u16> = arena.alloc(42_u16);

    unsafe {
        assert_eq!(read_val(b), 255);
        assert_eq!(read_val(i), 123456);
        assert_eq!(read_val(f), 3.14159);
        assert_eq!(read_val(s), 42);
    }
}

#[test]
fn test_complex_structs() {
    let arena = Arena::with_capacity(1024, None);

    let p1: NonNull<Point> = arena.alloc(Point {
        x: 10,
        y: 20,
    });
    let p2: NonNull<Point> = arena.alloc(Point {
        x: -5,
        y: 15,
    });

    unsafe {
        assert_eq!(
            read_val(p1),
            Point {
                x: 10,
                y: 20
            }
        );
        assert_eq!(
            read_val(p2),
            Point {
                x: -5,
                y: 15
            }
        );

        (*p1.as_ptr()).x = 99;
        assert_eq!((*p1.as_ptr()).x, 99);
    }
}

#[test]
fn test_can_fit() {
    let arena = Arena::with_capacity(4, None);
    assert!(!arena.can_fit(size_of::<u64>(), align_of::<u64>()));
}

#[test]
fn test_helpers() {
    let arena = Arena::with_capacity(8, None);
    let _result = arena.alloc(0_i64);

    assert_eq!(arena.allocated_bytes(), 8);
    assert_eq!(arena.remaining_capacity(), 0);
}

#[test]
fn test_reset() {
    let mut arena = Arena::new(None);
    let _var = arena.alloc(1_u32);
    arena.reset();
    let var: NonNull<usize> = arena.alloc(19_usize);
    unsafe { assert_eq!(read_val(var), 19) };
}

#[test]
fn test_alloc_slice_uninitialized() {
    let arena = Arena::with_capacity(1024, None);
    let ptr: NonNull<u8> = arena.alloc_slice(4);
    let slice = unsafe { slice_from_nonnull_mut(ptr.cast::<i32>(), 4) };

    for (i, val) in slice
        .iter_mut()
        .enumerate()
    {
        *val = (i as i32 + 1) * 10;
    }

    assert_eq!(slice, &[10, 20, 30, 40]);
}

#[test]
fn test_alloc_layout_basic_size_and_write() {
    let arena = Arena::with_capacity(256, None);
    let layout = Layout::from_size_align(16, 1).unwrap();

    let ptr: NonNull<u8> = arena.alloc_layout(layout);
    let buf = unsafe { slice_from_nonnull_mut(ptr, 16) };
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
        let ptr: NonNull<u8> = arena.alloc_layout(layout);
        let buf = unsafe { slice_from_nonnull_mut(ptr, 24) };

        assert_eq!(buf.len(), 24);
        assert_eq!((buf.as_ptr() as usize) % align, 0, "align {align}");
    }
}

#[test]
fn test_alloc_layout_zero_size() {
    let arena = Arena::with_capacity(64, None);
    let layout = Layout::from_size_align(0, 8).unwrap();

    let ptr: NonNull<u8> = arena.alloc_layout(layout);
    let buf = unsafe { slice_from_nonnull(ptr, 0) };
    assert!(buf.is_empty());
}

#[test]
fn test_alloc_layout_exact_fit_uses_all_capacity() {
    let arena = Arena::with_capacity(8, None);
    let layout = Layout::from_size_align(8, 1).unwrap();

    assert!(arena.can_fit(layout.size(), layout.align()));
    let ptr: NonNull<u8> = arena.alloc_layout(layout);
    let buf = unsafe { slice_from_nonnull_mut(ptr, 8) };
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

    unsafe {
        let sa = slice_from_nonnull_mut(a, 16);
        let sb = slice_from_nonnull_mut(b, 16);
        let sc = slice_from_nonnull_mut(c, 16);

        sa.fill(0xAA);
        sb.fill(0xBB);
        sc.fill(0xCC);

        assert!(
            sa.iter()
                .all(|&x| x == 0xAA)
        );
        assert!(
            sb.iter()
                .all(|&x| x == 0xBB)
        );
        assert!(
            sc.iter()
                .all(|&x| x == 0xCC)
        );
    }

    let (pa, pb, pc) = (a.as_ptr() as usize, b.as_ptr() as usize, c.as_ptr() as usize);
    assert!(pa + 16 <= pb);
    assert!(pb + 16 <= pc);
}

#[test]
fn test_alloc_layout_interleaved_with_typed_alloc() {
    let arena = Arena::with_capacity(512, None);

    let x: NonNull<u32> = arena.alloc(0xDEAD_BEEF_u32);
    let raw = arena.alloc_layout(Layout::from_size_align(8, 8).unwrap());
    let y: NonNull<u64> = arena.alloc(77_u64);

    unsafe {
        let sraw = slice_from_nonnull_mut(raw, 8);
        sraw.fill(0x11);

        assert_eq!(read_val(x), 0xDEAD_BEEF);
        assert_eq!(read_val(y), 77);
        assert!(
            sraw.iter()
                .all(|&b| b == 0x11)
        );
    }
}

#[test]
fn test_alloc_layout_high_alignment_64() {
    let arena = Arena::with_capacity(512, None);
    let _skew = arena.alloc(1_u8);

    let layout = Layout::from_size_align(64, 64).unwrap();
    let ptr = arena.alloc_layout(layout);
    let buf = unsafe { slice_from_nonnull_mut(ptr, 64) };

    assert_eq!(buf.len(), 64);
    assert_eq!((buf.as_ptr() as usize) % 64, 0);
}

#[test]
fn test_alloc_layout_aligned_block_type_layout() {
    let arena = Arena::with_capacity(512, None);
    let _skew = arena.alloc(1_u8);

    let layout = Layout::new::<AlignedBlock>();
    let ptr = arena.alloc_layout(layout);
    let buf = unsafe { slice_from_nonnull_mut(ptr, layout.size()) };

    assert_eq!(buf.len(), layout.size());
    assert_eq!((buf.as_ptr() as usize) % layout.align(), 0);
}

#[test]
fn test_alloc_layout_many_small_allocations_stay_distinct() {
    let arena = Arena::with_capacity(512, None);
    let layout = Layout::from_size_align(8, 8).unwrap();

    let ptrs: Vec<NonNull<u8>> = (0..16)
        .map(|_| arena.alloc_layout(layout))
        .collect();
    unsafe {
        for (i, &p) in ptrs
            .iter()
            .enumerate()
        {
            let b = slice_from_nonnull_mut(p, 8);
            b.fill(i as u8);
        }
        for (i, &p) in ptrs
            .iter()
            .enumerate()
        {
            let b = slice_from_nonnull(p, 8);
            assert!(
                b.iter()
                    .all(|&x| x == i as u8),
                "buffer {i} corrupted"
            );
        }
    }

    let mut starts: Vec<usize> = ptrs
        .iter()
        .map(|p| p.as_ptr() as usize)
        .collect();
    starts.sort_unstable();
    for w in starts.windows(2) {
        assert!(w[0] + 8 <= w[1]);
    }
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
    let buf = unsafe { slice_from_nonnull_mut(second, 32) };

    assert_eq!(buf.len(), 32);
    assert_eq!(second.as_ptr() as usize, first_ptr);
}

#[test]
fn test_alloc_layout_after_reset_restores_capacity() {
    let mut arena = Arena::with_capacity(64, None);
    let initial_remaining = arena.remaining_capacity();

    let _ = arena.alloc_layout(Layout::from_size_align(32, 8).unwrap());
    assert!(arena.remaining_capacity() < initial_remaining);

    arena.reset();
    assert_eq!(arena.remaining_capacity(), initial_remaining);
    assert_eq!(arena.allocated_bytes(), 0);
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
fn test_zeroed_array_slice() {
    let arena = Arena::new(None);
    let var = arena.alloc_slice::<i32>(10);

    for i in 0..var.len() {
        assert_eq!(var[i], 0);
    }
}
