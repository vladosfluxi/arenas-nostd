use arenas_nostd::{
    Arenas,
    arena::Arena,
};
use core::alloc::Layout;
use std::mem;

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

    let _b: &mut u64 = arenas.alloc(42_u64);
    let after_u64 = arenas.allocated_bytes();
    assert!(after_u64 >= after_u8 + mem::size_of::<u64>());
}

#[test]
fn total_capacity_grows_when_spilling_into_new_chunk() {
    let arenas = Arenas::with_capacity(64);
    let initial_cap = arenas.total_capacity();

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
