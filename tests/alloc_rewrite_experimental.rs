mod common;

use arenas_nostd::Arenas;
use common::{
    AlignedBlock,
    AlignedItem,
    Point,
};
use core::{
    alloc::Layout,
    cell::Cell,
    mem::{
        align_of,
        size_of,
    },
    ptr,
};
#[repr(align(64))]
#[derive(Debug, PartialEq, Eq, Default)]
struct Aligned64 {
    a: u64,
    b: u64,
}

struct Zst;

#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
struct Pair(u32, u16);

#[test]
fn allocates_aligned_slot_for_single_value() {
    let arenas = Arenas::new();
    let r: &mut u64 = arenas.alloc_using_layout(42);

    let addr = r as *const u64 as usize;
    assert_ne!(addr, 0);
    assert_eq!(addr % align_of::<u64>(), 0);
}

#[test]
fn consecutive_allocations_do_not_overlap() {
    let arenas = Arenas::new();
    let a: &mut u128 = arenas.alloc_using_layout(1);
    let b: &mut u128 = arenas.alloc_using_layout(2);

    let addr_a = a as *const u128 as usize;
    let addr_b = b as *const u128 as usize;

    assert_ne!(addr_a, addr_b);
    assert!(
        addr_b >= addr_a + size_of::<u128>() || addr_a >= addr_b + size_of::<u128>(),
        "overlapping allocations: {addr_a:#x} and {addr_b:#x}"
    );
}

#[test]
fn over_aligned_type_respects_alignment() {
    let arenas = Arenas::new();
    let r: &mut Aligned64 = arenas.alloc_using_layout(Aligned64 {
        a: 0,
        b: 0,
    });

    let addr = r as *const Aligned64 as usize;
    assert_eq!(addr % align_of::<Aligned64>(), 0);
}

#[test]
fn triggers_chunk_rollover_under_repeated_allocs() {
    let arenas = Arenas::new();
    let mut last_addr = 0usize;

    for i in 0..4_096usize {
        let r: &mut [u8; 256] = arenas.alloc_using_layout([i as u8; 256]);
        let addr = r.as_ptr() as usize;
        assert_ne!(addr, 0);
        assert_eq!(addr % align_of::<[u8; 256]>(), 0);
        assert_ne!(addr, last_addr);
        last_addr = addr;
    }
}

#[test]
fn zst_allocation_does_not_panic_or_return_null() {
    let arenas = Arenas::new();
    let r: &mut Zst = arenas.alloc_using_layout(Zst);
    let addr = r as *const Zst as usize;
    assert_ne!(addr, 0);
}

#[test]
fn value_roundtrip_check() {
    let arenas = Arenas::new();
    let r: &mut u64 = arenas.alloc_using_layout(0xDEAD_BEEF_CAFE_BABEu64);
    assert_eq!(*r, 0xDEAD_BEEF_CAFE_BABEu64);
}

// ALLOC SLICE USING LAYOUT

#[test]
fn basic_len_alignment_and_disjointness() {
    let arena = Arenas::with_capacity(1024);

    let s1 = arena.alloc_slice_using_layout::<u64>(8);
    assert_eq!(s1.len(), 8);
    assert_eq!(s1.as_ptr() as usize % align_of::<u64>(), 0);
    for (i, slot) in s1
        .iter_mut()
        .enumerate()
    {
        *slot = (i as u64) + 1;
    }

    let s2 = arena.alloc_slice_using_layout::<u64>(4);
    assert_eq!(s2.len(), 4);
    assert_eq!(s2.as_ptr() as usize % align_of::<u64>(), 0);
    assert!(!ranges_overlap(s1, s2));
    assert_eq!(s1[0], 1);
    assert_eq!(s1[7], 8);
}

#[test]
fn overaligned_type_respects_alignment_after_unaligned_bytes() {
    let arena = Arenas::with_capacity(4096);

    let _pad = arena.alloc_slice_using_layout::<u8>(3);
    let s = arena.alloc_slice_using_layout::<Aligned64>(4);

    assert_eq!(s.len(), 4);
    assert_eq!(s.as_ptr() as usize % align_of::<Aligned64>(), 0);
    for (i, item) in s
        .iter_mut()
        .enumerate()
    {
        item.a = i as u64;
        item.b = (i as u64) * 10;
    }
    assert_eq!(s[3].b, 30);
}

#[test]
fn triggers_next_chunk_and_marks_dirty_when_full() {
    let arena = Arenas::with_capacity(64);
    let initial_chunks = arena.chunk_count();

    let big = arena.alloc_slice_using_layout::<u64>(128);
    assert_eq!(big.len(), 128);
    assert!(arena.chunk_count() > initial_chunks);
    assert!(arena.allocated_bytes() > 0);

    big[0] = 0xDEAD_BEEF_CAFE_BABE;
    big[127] = 0x1122_3344_5566_7788;
    assert_eq!(big[0], 0xDEAD_BEEF_CAFE_BABE);
    assert_eq!(big[127], 0x1122_3344_5566_7788);
}

#[test]
fn zero_count_returns_empty_aligned_slice() {
    let arena = Arenas::with_capacity(256);
    let chunks_before = arena.chunk_count();
    let cap_before = arena.total_capacity();

    let empty_u8 = arena.alloc_slice_using_layout::<u8>(0);
    assert!(empty_u8.is_empty());
    assert_eq!(empty_u8.as_ptr() as usize % align_of::<u8>(), 0);

    let empty_aligned = arena.alloc_slice_using_layout::<Aligned64>(0);
    assert!(empty_aligned.is_empty());
    assert_eq!(empty_aligned.as_ptr() as usize % align_of::<Aligned64>(), 0);

    assert_eq!(arena.chunk_count(), chunks_before);
    assert_eq!(arena.total_capacity(), cap_before);
}

#[test]
fn zst_slice_does_not_grow_chunks() {
    let arena = Arenas::with_capacity(64);
    let chunks_before = arena.chunk_count();
    let cap_before = arena.total_capacity();

    let zs = arena.alloc_slice_using_layout::<()>(10_000);
    assert_eq!(zs.len(), 10_000);
    assert_eq!(arena.chunk_count(), chunks_before);
    assert_eq!(arena.total_capacity(), cap_before);
}

#[test]
fn interior_mutability_cells_stay_independent() {
    let arena = Arenas::with_capacity(512);
    let cells = arena.alloc_slice_using_layout::<Cell<u32>>(16);
    assert_eq!(cells.len(), 16);

    for (i, c) in cells
        .iter()
        .enumerate()
    {
        c.set(i as u32);
    }
    cells[5].set(4242);

    assert_eq!(cells[4].get(), 4);
    assert_eq!(cells[5].get(), 4242);
    assert_eq!(cells[6].get(), 6);
}

#[test]
fn reset_reuses_memory_for_new_slices() {
    let mut arena = Arenas::with_capacity(512);
    let s1 = arena.alloc_slice_using_layout::<Pair>(16);
    let addr1 = s1.as_ptr() as usize;
    for (i, p) in s1
        .iter_mut()
        .enumerate()
    {
        *p = Pair(i as u32, i as u16);
    }

    let chunks_before = arena.chunk_count();
    arena.reset();
    assert_eq!(arena.chunk_count(), chunks_before);
    assert_eq!(arena.allocated_bytes(), 0);

    let s2 = arena.alloc_slice_using_layout::<Pair>(16);
    assert_eq!(s2.len(), 16);
    assert_eq!(s2.as_ptr() as usize, addr1);
}

#[test]
#[should_panic]
fn saturating_mul_overflow_panics_on_layout_array() {
    let arena = Arenas::with_capacity(64);
    let _ = arena.alloc_slice_using_layout::<u64>(usize::MAX);
}

#[test]
fn layout_array_matches_size_align_contract() {
    let n = 7usize;
    let layout = Layout::array::<Pair>(n).unwrap();
    assert_eq!(layout.size(), size_of::<Pair>() * n);
    assert_eq!(layout.align(), align_of::<Pair>());
}

fn ranges_overlap<T>(a: &[T], b: &[T]) -> bool {
    let a_start = a.as_ptr() as usize;
    let a_end = a_start.saturating_add(size_of::<T>().saturating_mul(a.len()));
    let b_start = b.as_ptr() as usize;
    let b_end = b_start.saturating_add(size_of::<T>().saturating_mul(b.len()));
    ptr::addr_eq(a.as_ptr(), b.as_ptr()) || (a_start < b_end && b_start < a_end)
}
