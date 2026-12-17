#![cfg(feature = "collections")]

use arenas_nostd::{
    Arenas,
    collections::vec::Vec,
};

#[test]
fn new_in_creates_empty_zero_cap_vec() {
    let arena = Arenas::new();
    let v: Vec<'_, u32> = Vec::new_in(&arena);

    assert_eq!(v.len(), 0);
    assert_eq!(v.capacity(), 0);
}

#[test]
fn with_capacity_in_zero_keeps_zero_capacity() {
    let arena = Arenas::new();
    let v: Vec<'_, u64> = Vec::with_capacity_in(&arena, 0);

    assert_eq!(v.len(), 0);
    assert_eq!(v.capacity(), 0);
}

#[test]
fn with_capacity_in_sets_requested_capacity() {
    let arena = Arenas::new();
    let cap = 8;
    let v: Vec<'_, u64> = Vec::with_capacity_in(&arena, cap);

    assert_eq!(v.len(), 0);
    assert_eq!(v.capacity(), cap);
}

#[test]
fn with_capacity_in_handles_zst() {
    let arena = Arenas::new();
    let cap = 16;
    let v: Vec<'_, ()> = Vec::with_capacity_in(&arena, cap);

    assert_eq!(v.len(), 0);
    assert_eq!(v.capacity(), cap);
}
