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
