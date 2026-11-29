use core::mem::{
    align_of,
    size_of,
};

use rarena::arena::{
    AllocError,
    Arena,
};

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
fn test_out_of_memory_error() {
    let arena = Arena::with_capacity(4, None);

    let result = arena.try_alloc(size_of::<u64>(), align_of::<u64>());

    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), AllocError::OutOfMemory);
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
