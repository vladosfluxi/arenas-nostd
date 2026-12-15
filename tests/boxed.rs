#![cfg(feature = "boxed")]

use arenas_nostd::{
    Arenas,
    boxed::Box,
};
use core::cell::Cell;

use core::borrow::{
    Borrow,
    BorrowMut,
};

use core::fmt::{
    self,
    Write,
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

impl fmt::Display for FlagOnDrop<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "val={}", self.value)
    }
}

impl fmt::Debug for FlagOnDrop<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FlagOnDrop")
            .field("value", &self.value)
            .finish()
    }
}
#[test]
fn new_in_constructs_box_and_reads_value() {
    let arenas = Arenas::new();
    let b = Box::new_in(&arenas, 42_u64);
    assert_eq!(*b, 42);
    assert_eq!(*b.as_ref(), 42);
}

#[test]
fn deref_mut_and_as_mut_update_value() {
    let arenas = Arenas::new();
    let mut b = Box::new_in(&arenas, 99_i32);
    *b = 123_i32;
    assert_eq!(*b, 123);
    *b.as_mut() = 456_i32;
    assert_eq!(*b.as_ref(), 456);
}

#[test]
fn as_ptr_returns_valid_const_pointer() {
    let arenas = Arenas::new();
    let b = Box::new_in(&arenas, 77_u64);
    let ptr = unsafe { b.as_ptr() };
    assert!(!ptr.is_null());
    assert_eq!(unsafe { *ptr }, 77);
}

#[test]
fn as_ptr_mut_allows_writing_value() {
    let arenas = Arenas::new();
    let b = Box::new_in(&arenas, 10_i32);
    let ptr = unsafe { b.as_ptr_mut() };
    assert!(!ptr.is_null());
    unsafe {
        *ptr = 25_i32;
    }
    assert_eq!(*b, 25);
    assert_eq!(unsafe { *b.as_ptr() }, 25);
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
    assert_eq!(*z.as_ref(), ());
    assert!(!unsafe { z.as_ptr() }.is_null());
    assert!(!unsafe { z.as_ptr_mut() }.is_null());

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
fn into_inner_extracts_value_and_drops_once_when_dropped() {
    let arenas = Arenas::new();
    let dropped = Cell::new(false);
    let inner = {
        let b = Box::new_in(
            &arenas,
            FlagOnDrop {
                dropped: &dropped,
                value: 88,
            },
        );
        b.into_inner()
    };
    assert_eq!(inner.value, 88);
    assert!(!dropped.get());
    drop(inner);
    assert!(dropped.get());
}

#[test]
fn into_raw_skips_box_drop_and_can_reconstruct_with_from_raw() {
    let arenas = Arenas::new();
    let dropped = Cell::new(false);
    let raw = {
        let b = Box::new_in(
            &arenas,
            FlagOnDrop {
                dropped: &dropped,
                value: 55,
            },
        );
        b.into_raw()
    };
    assert!(!raw.is_null());
    assert!(!dropped.get());
    assert_eq!(unsafe { (*raw).value }, 55);

    let b2 = unsafe { Box::from_raw(raw) };
    drop(b2);
    assert!(dropped.get());
}

#[test]
fn leak_returns_mutable_ref_and_skips_box_drop() {
    let arenas = Arenas::new();
    let dropped = Cell::new(false);
    let leaked: &mut FlagOnDrop<'_> = {
        let b = Box::new_in(
            &arenas,
            FlagOnDrop {
                dropped: &dropped,
                value: 19,
            },
        );
        b.leak()
    };
    assert!(!dropped.get());
    assert_eq!(leaked.value, 19);
    leaked.value = 21;
    assert_eq!(leaked.value, 21);
    assert!(!dropped.get());
}

#[test]
fn multiple_boxes_in_same_arena_have_distinct_pointers() {
    let arenas = Arenas::new();
    let a = Box::new_in(&arenas, 1_u32);
    let b = Box::new_in(&arenas, 2_u32);
    let c = Box::new_in(&arenas, 3_u32);
    assert_eq!(*a, 1);
    assert_eq!(*b, 2);
    assert_eq!(*c, 3);
    assert_ne!(unsafe { a.as_ptr() }, unsafe { b.as_ptr() });
    assert_ne!(unsafe { b.as_ptr() }, unsafe { c.as_ptr() });
    assert_ne!(unsafe { a.as_ptr_mut() }, unsafe { b.as_ptr_mut() });
}

#[test]
fn test_eq_ne() {
    let arenas = Arenas::new();
    let a = Box::new_in(&arenas, 1_u32);
    let b = Box::new_in(&arenas, 1_u32);
    let c = Box::new_in(&arenas, 2_u32);

    assert!(a == b);
    assert!(b != c);
}

#[test]
fn test_gt_ge_le_lt() {
    let arenas = Arenas::new();
    let a = Box::new_in(&arenas, 1_u32);
    let b = Box::new_in(&arenas, 1_u32);
    let c = Box::new_in(&arenas, 2_u32);
    let d = Box::new_in(&arenas, 10_u32);

    assert!(a >= b);
    assert!(b <= c);
}

#[test]
fn borrow_returns_shared_ref_without_consuming_or_dropping() {
    let arenas = Arenas::new();
    let dropped = Cell::new(false);
    let b = Box::new_in(
        &arenas,
        FlagOnDrop {
            dropped: &dropped,
            value: 10,
        },
    );

    let r: &FlagOnDrop<'_> = Borrow::borrow(&b);
    assert_eq!(r.value, 10);
    assert!(!dropped.get());

    drop(b);
    assert!(dropped.get());
}

#[test]
fn borrow_mut_updates_value_in_place_and_preserves_drop() {
    let arenas = Arenas::new();
    let dropped = Cell::new(false);
    let mut b = Box::new_in(
        &arenas,
        FlagOnDrop {
            dropped: &dropped,
            value: 10,
        },
    );

    {
        let m: &mut FlagOnDrop<'_> = BorrowMut::borrow_mut(&mut b);
        assert_eq!(m.value, 10);
        m.value = 25;
    }

    assert_eq!(b.value, 25);
    assert!(!dropped.get());

    drop(b);
    assert!(dropped.get());
}

#[test]
fn borrow_works_with_generic_borrow_bound() {
    fn read_borrowed<B: Borrow<i32>>(item: &B) -> i32 {
        *item.borrow()
    }

    let arenas = Arenas::new();
    let b = Box::new_in(&arenas, 42_i32);
    assert_eq!(read_borrowed(&b), 42);
}

#[test]
fn borrow_mut_works_with_generic_borrow_mut_bound() {
    fn add_ten<B: BorrowMut<i32>>(item: &mut B) {
        *item.borrow_mut() += 10;
    }

    let arenas = Arenas::new();
    let mut b = Box::new_in(&arenas, 32_i32);
    add_ten(&mut b);
    assert_eq!(*b, 42);
}

#[test]
fn display_formats_inner_value_without_dropping() {
    let arenas = Arenas::new();
    let dropped = Cell::new(false);
    let b = Box::new_in(
        &arenas,
        FlagOnDrop {
            dropped: &dropped,
            value: 77,
        },
    );

    let mut out = String::new();
    write!(&mut out, "{b}").unwrap();

    assert_eq!(out, "val=77");
    assert!(!dropped.get());

    drop(b);
    assert!(dropped.get());
}

#[test]
fn debug_formats_inner_value_and_alternate_layout() {
    let arenas = Arenas::new();
    let binding = Cell::new(false);
    let b = Box::new_in(
        &arenas,
        FlagOnDrop {
            dropped: &binding,
            value: 13,
        },
    );

    let compact = format!("{b:?}");
    let pretty = format!("{b:#?}");

    assert_eq!(compact, "FlagOnDrop { value: 13 }");
    assert!(pretty.contains("FlagOnDrop"));
    assert!(pretty.contains("value: 13"));
}

#[test]
fn println_works_with_display_and_debug() {
    let arenas = Arenas::new();
    let num = Box::new_in(&arenas, 42_u32);

    println!("display: {num}");
    println!("debug: {num:?}");
    assert_eq!(*num, 42);
}
