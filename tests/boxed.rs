#![cfg(feature = "boxed")]

use arenas_nostd::{
    Arenas,
    boxed::Box,
};
use core::{
    cell::Cell,
    ops::{
        Deref,
        DerefMut,
    },
};

struct FlagOnDrop<'a> {
    dropped: &'a Cell<bool>,
    value: u64,
}

impl Drop for FlagOnDrop<'_> {
    fn drop(&mut self) {
        self.dropped
            .set(true);
    }
}

#[test]
fn new_in_constructs_box_and_reads_value() {
    let arenas = Arenas::new();
    let b = Box::new_in(&arenas, 42_u64);
    assert_eq!(*b, 42);
}

#[test]
fn deref_mut_updates_value() {
    let arenas = Arenas::new();
    let mut b = Box::new_in(&arenas, 99_i32);
    *b = 123_i32;
    assert_eq!(*b, 123);
}

#[test]
fn from_raw_constructs_box_from_pointer() {
    let arenas = Arenas::new();
    let mut val = 99_i32;
    let b = unsafe { Box::from_raw(&mut val as *mut i32) };
    assert_eq!(*b, 99);
}

#[test]
fn zst_construction_and_from_raw() {
    let arenas = Arenas::new();
    let z = Box::new_in(&arenas, ());
    assert_eq!(*z, ());

    let mut unit = ();
    let z2 = unsafe { Box::from_raw(&mut unit as *mut ()) };
    assert_eq!(*z2, ());
}

#[test]
fn drop_runs_on_scope_exit() {
    let arenas = Arenas::new();
    let dropped = Cell::new(false);
    {
        let b = Box::new_in(
            &arenas,
            FlagOnDrop {
                dropped: &dropped,
                value: 7,
            },
        );
        assert_eq!(b.value, 7);
        assert!(!dropped.get());
    }
    assert!(dropped.get());
}

#[test]
fn multiple_boxes_in_same_arena() {
    let arenas = Arenas::new();
    let a = Box::new_in(&arenas, 1_u32);
    let b = Box::new_in(&arenas, 2_u32);
    let c = Box::new_in(&arenas, 3_u32);
    assert_eq!(*a, 1);
    assert_eq!(*b, 2);
    assert_eq!(*c, 3);
}
