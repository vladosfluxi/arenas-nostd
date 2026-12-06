use core::mem::{
    align_of,
    size_of,
};

use std::alloc::Layout;

use arenas_nostd::arena::Arena;

#[test]
fn test_init() {
    let arena = Arena::new(None);
    let val = arena.alloc(1_u32);
    assert_eq!(*val, 1);
}

#[test]
fn test_array_alloc() {
    let arena = Arena::new(None);
    let arr = arena.alloc([1, 2, 3, 4]);
    assert_eq!(arr, &[1, 2, 3, 4]);
}

#[test]
fn test_with_cap() {
    let arena = Arena::with_capacity(10 * 1024, None);
    let val = arena.alloc(7_u64);
    assert_eq!(*val, 7);
}

#[test]
fn test_default_new() {
    let arena = Arena::new(None);
    let num = arena.alloc(42_i32);
    assert_eq!(*num, 42);

    *num = 100;
    assert_eq!(*num, 100);
}

#[test]
fn test_array_allocation() {
    let arena = Arena::new(None);
    let arr = arena.alloc([1, 2, 3, 3, 4]);
    assert_eq!(arr[1], 2);
}

#[test]
fn test_multiple_types_and_alignment() {
    let arena = Arena::with_capacity(1024, None);

    let _k = arena.alloc([1, 2, 3, 4, 5]);
    let b = arena.alloc(255_u8);
    let i = arena.alloc(123456_u64);
    let f = arena.alloc(3.14159_f32);
    let s = arena.alloc(42_u16);

    assert_eq!(*b, 255);
    assert_eq!(*i, 123456);
    assert_eq!(*f, 3.14159);
    assert_eq!(*s, 42);
}

#[test]
fn test_complex_structs() {
    #[derive(Debug, PartialEq)]
    struct Point {
        x: i32,
        y: i32,
    }

    let arena = Arena::with_capacity(1024, None);

    let p1 = arena.alloc(Point {
        x: 10,
        y: 20,
    });
    let p2 = arena.alloc(Point {
        x: -5,
        y: 15,
    });

    assert_eq!(
        *p1,
        Point {
            x: 10,
            y: 20,
        }
    );
    assert_eq!(
        *p2,
        Point {
            x: -5,
            y: 15,
        }
    );

    p1.x = 99;
    assert_eq!(p1.x, 99);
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
    let var = arena.alloc(19_usize);
    assert_eq!(*var, 19);
}

#[test]
fn test_alloc_slice_uninitialized() {
    let arena = Arena::with_capacity(1024, None);

    let slice: &mut [i32] = arena.alloc_slice(4);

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
    // worst case: sum over aligns of (1 + (align - 1) + 24) = 295 bytes, so 1024 is safe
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
    // align 1 so no padding can push this past the capacity
    let arena = Arena::with_capacity(8, None);
    let layout = Layout::from_size_align(8, 1).unwrap();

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
    // 3 * (16 + up to 7 padding) = 69 bytes max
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
    // 4 + 8 + 8 plus padding is well under 512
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
    // worst case: 1 + 63 padding + 64 = 128 bytes
    let arena = Arena::with_capacity(512, None);
    let _skew = arena.alloc(1_u8);

    let layout = Layout::from_size_align(64, 64).unwrap();
    let buf = arena.alloc_layout(layout);

    assert_eq!(buf.len(), 64);
    assert_eq!((buf.as_ptr() as usize) % 64, 0);
}

#[test]
fn test_alloc_layout_aligned_block_type_layout() {
    #[repr(align(64))]
    #[allow(dead_code)]
    struct AlignedBlock([u8; 24]);

    let arena = Arena::with_capacity(512, None);
    let _skew = arena.alloc(1_u8);

    let layout = Layout::new::<AlignedBlock>();
    let buf = arena.alloc_layout(layout);

    assert_eq!(buf.len(), layout.size());
    assert_eq!((buf.as_ptr() as usize) % layout.align(), 0);
}

#[test]
fn test_alloc_layout_many_small_allocations_stay_distinct() {
    // 16 * (8 + up to 7 padding) = 240 bytes max
    let arena = Arena::with_capacity(512, None);
    let layout = Layout::from_size_align(8, 8).unwrap();

    let mut bufs: Vec<&mut [u8]> = (0..16)
        .map(|_| arena.alloc_layout(layout))
        .collect();
    for (i, b) in bufs
        .iter_mut()
        .enumerate()
    {
        b.fill(i as u8);
    }
    for (i, b) in bufs
        .iter()
        .enumerate()
    {
        assert!(
            b.iter()
                .all(|&x| x == i as u8),
            "buffer {i} corrupted"
        );
    }

    let mut starts: Vec<usize> = bufs
        .iter()
        .map(|b| b.as_ptr() as usize)
        .collect();
    starts.sort_unstable();
    for w in starts.windows(2) {
        assert!(w[0] + 8 <= w[1]);
    }
}

#[test]
fn test_alloc_layout_after_reset_reuses_memory() {
    // 32 + up to 7 padding fits in 64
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
