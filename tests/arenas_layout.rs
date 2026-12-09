use arenas_nostd::Arenas;
use std::{
    mem,
    vec::Vec,
};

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
