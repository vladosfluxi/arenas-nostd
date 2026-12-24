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

#[test]
fn test_alloc_primitives_and_mutate() {
    let arenas = Arenas::new();
    let n: &mut i32 = arenas.alloc(10_i32);
    assert_eq!(*n, 10);

    *n = 25;
    assert_eq!(*n, 25);
}

#[test]
fn test_alloc_struct_and_compare() {
    let arenas = Arenas::new();
    let p1: &mut Point = arenas.alloc(Point {
        x: 1,
        y: 2,
    });
    let p2: &mut Point = arenas.alloc(Point {
        x: -5,
        y: 12,
    });

    assert_eq!(
        *p1,
        Point {
            x: 1,
            y: 2
        }
    );
    assert_eq!(
        *p2,
        Point {
            x: -5,
            y: 12
        }
    );

    p2.x = 7;
    assert_eq!(
        *p2,
        Point {
            x: 7,
            y: 12
        }
    );
}

#[test]
fn test_alloc_grows_across_chunks() {
    let arenas = Arenas::with_capacity(size_of::<Point>());

    let first = arenas.alloc(Point {
        x: 1,
        y: 1,
    });
    let second = arenas.alloc(Point {
        x: 2,
        y: 2,
    });
    let third = arenas.alloc(Point {
        x: 3,
        y: 3,
    });

    assert_eq!(
        *first,
        Point {
            x: 1,
            y: 1
        }
    );
    assert_eq!(
        *second,
        Point {
            x: 2,
            y: 2
        }
    );
    assert_eq!(
        *third,
        Point {
            x: 3,
            y: 3
        }
    );
}

#[test]
fn test_alloc_array_primitives_and_mutate() {
    let arenas = Arenas::with_capacity(128);
    let arr: &mut [i32; 4] = arenas.alloc([10, 20, 30, 40]);

    assert_eq!(*arr, [10, 20, 30, 40]);
    arr[0] = -5;
    arr[2] = 77;
    assert_eq!(*arr, [-5, 20, 77, 40]);
}

#[test]
fn test_alloc_array_structs() {
    let arenas = Arenas::new();
    let arr: &mut [Point; 2] = arenas.alloc([
        Point {
            x: 1,
            y: 2,
        },
        Point {
            x: 3,
            y: 4,
        },
    ]);

    assert_eq!(
        arr[0],
        Point {
            x: 1,
            y: 2
        }
    );
    assert_eq!(
        arr[1],
        Point {
            x: 3,
            y: 4
        }
    );

    arr[1].x = 9;
    assert_eq!(
        arr[1],
        Point {
            x: 9,
            y: 4
        }
    );
}

#[test]
fn test_alloc_zero_sized_array() {
    let arenas = Arenas::with_capacity(64);
    let empty: &mut [Point; 0] = arenas.alloc([]);

    assert_eq!(empty.len(), 0);
}

#[test]
fn test_alloc_array_alignment_after_unaligned_alloc() {
    let arenas = Arenas::with_capacity(256);
    let _byte = arenas.alloc(7_u8);

    let arr: &mut [AlignedItem; 3] = arenas.alloc([AlignedItem(1), AlignedItem(2), AlignedItem(3)]);

    assert_eq!((arr.as_ptr() as usize) % align_of::<AlignedItem>(), 0);
    assert_eq!(*arr, [AlignedItem(1), AlignedItem(2), AlignedItem(3)]);
}

#[test]
fn test_alloc_array_grows_across_chunks() {
    let arenas = Arenas::with_capacity(32);

    for i in 0..20_i32 {
        let base = i * 4;
        let arr: &mut [i32; 4] = arenas.alloc([base, base + 1, base + 2, base + 3]);
        assert_eq!(*arr, [base, base + 1, base + 2, base + 3]);
    }
}
