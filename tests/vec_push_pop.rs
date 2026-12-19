#![cfg(feature = "collections")]

use arenas_nostd::{
    Arenas,
    collections::vec::Vec,
};

#[test]
fn push_grows_geometrically_and_preserves_order() {
    let arena = Arenas::new();
    let mut vec: Vec<i32> = Vec::new_in(&arena);

    assert_eq!(vec.capacity(), 0);
    assert_eq!(vec.len(), 0);

    for i in 0..4 {
        vec.push(i);
        assert_eq!(vec.capacity(), 4);
    }
    assert_eq!(vec.len(), 4);

    // Trigger 4 -> 8 growth
    vec.push(4);
    assert_eq!(vec.capacity(), 8);
    assert_eq!(vec.len(), 5);

    for i in 5..9 {
        vec.push(i);
    }
    // Trigger 8 -> 16 growth
    assert_eq!(vec.capacity(), 16);
    assert_eq!(vec.len(), 9);

    // Drain and verify every element survived growth (catches len - 1 / saturating_sub bugs)
    for expected in (0..9).rev() {
        assert_eq!(vec.pop(), Some(expected));
    }
    assert_eq!(vec.pop(), None);
}

#[test]
fn push_within_with_capacity_does_not_grow() {
    let arena = Arenas::new();
    let mut vec: Vec<i32> = Vec::with_capacity_in(&arena, 4);

    assert_eq!(vec.capacity(), 4);

    for i in 10..14 {
        vec.push(i);
    }

    assert_eq!(vec.len(), 4);
    assert_eq!(vec.capacity(), 4);
}

#[test]
fn push_after_exact_capacity_grows_once() {
    let arena = Arenas::new();
    let mut vec: Vec<i32> = Vec::with_capacity_in(&arena, 2);

    vec.push(1);
    vec.push(2);
    assert_eq!(vec.capacity(), 2);

    vec.push(3);
    assert_eq!(vec.len(), 3);
    assert_eq!(vec.capacity(), 4);
    assert_eq!(vec.pop(), Some(3));
    assert_eq!(vec.pop(), Some(2));
    assert_eq!(vec.pop(), Some(1));
}

#[test]
fn push_zst_tracks_len_without_alloc_panic() {
    let arena = Arenas::new();
    let mut vec: Vec<()> = Vec::new_in(&arena);

    for _ in 0..32 {
        vec.push(());
    }

    assert_eq!(vec.len(), 32);
}

#[test]
fn pop_empty_returns_none() {
    let arena = Arenas::new();
    let mut vec: Vec<i32> = Vec::new_in(&arena);

    assert_eq!(vec.pop(), None);
    assert_eq!(vec.len(), 0);
}

#[test]
fn pop_lifo_order_and_capacity_preserved() {
    let arena = Arenas::new();
    let mut vec: Vec<i32> = Vec::new_in(&arena);

    for i in 0..6 {
        vec.push(i);
    }
    let cap_before = vec.capacity();

    assert_eq!(vec.pop(), Some(5));
    assert_eq!(vec.pop(), Some(4));
    assert_eq!(vec.len(), 4);
    assert_eq!(vec.capacity(), cap_before);

    assert_eq!(vec.pop(), Some(3));
    assert_eq!(vec.pop(), Some(2));
    assert_eq!(vec.pop(), Some(1));
    assert_eq!(vec.pop(), Some(0));
    assert_eq!(vec.pop(), None);
    assert_eq!(vec.len(), 0);
}

#[test]
fn pop_then_push_reuses_slot_cleanly() {
    let arena = Arenas::new();
    let mut vec: Vec<i32> = Vec::with_capacity_in(&arena, 4);

    vec.push(1);
    vec.push(2);
    assert_eq!(vec.pop(), Some(2));

    vec.push(99);
    assert_eq!(vec.len(), 2);
    assert_eq!(vec.pop(), Some(99));
    assert_eq!(vec.pop(), Some(1));
    assert_eq!(vec.pop(), None);
}

#[test]
fn pop_non_copy_drops_only_popped_value() {
    use core::sync::atomic::{
        AtomicUsize,
        Ordering,
    };

    struct DropCounter<'a>(&'a AtomicUsize);
    impl Drop for DropCounter<'_> {
        fn drop(&mut self) {
            self.0
                .fetch_add(1, Ordering::SeqCst);
        }
    }

    let drops = AtomicUsize::new(0);
    let arena = Arenas::new();

    {
        let mut vec: Vec<DropCounter<'_>> = Vec::new_in(&arena);
        vec.push(DropCounter(&drops));
        vec.push(DropCounter(&drops));
        vec.push(DropCounter(&drops));

        let popped = vec
            .pop()
            .expect("should have item");
        drop(popped);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
        assert_eq!(vec.len(), 2);
    }

    // Remaining 2 elements should drop when `vec` goes out of scope (if `Drop` is implemented).
    assert_eq!(drops.load(Ordering::SeqCst), 3);
}

#[test]
fn pop_zst() {
    let arena = Arenas::new();
    let mut vec: Vec<()> = Vec::new_in(&arena);

    vec.push(());
    vec.push(());
    assert_eq!(vec.len(), 2);
    assert_eq!(vec.pop(), Some(()));
    assert_eq!(vec.pop(), Some(()));
    assert_eq!(vec.pop(), None);
}
