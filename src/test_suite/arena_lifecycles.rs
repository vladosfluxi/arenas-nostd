extern crate alloc as core_alloc;
use crate::Arenas;

use core_alloc::vec::Vec;

use super::common::{
    AlignedBlock,
    AlignedItem,
    Point,
};
use core_alloc::alloc::{
    Layout,
    alloc,
    handle_alloc_error,
};

use crate::Arena;

use core::{
    cell::Cell,
    ptr::NonNull,
};

/// Moves an `Arena` onto the heap, the same way `Arenas` stores its chunks.
fn boxed_node(arena: Arena) -> NonNull<Arena> {
    let layout = Layout::new::<Arena>();
    let raw = unsafe { alloc(layout) };
    let ptr = NonNull::new(raw.cast::<Arena>()).unwrap_or_else(|| handle_alloc_error(layout));
    unsafe {
        ptr.as_ptr()
            .write(arena);
    }
    ptr
}

#[test]
fn test_new_sets_current_and_doubles_capacity() {
    let mut base = Arena::new(None);
    let expected_next_cap = base.get_capacity() * 2;
    base.dealloc();

    let arenas = Arenas::new();
    let current_ptr = arenas
        .current
        .get();
    assert_ne!(current_ptr.as_ptr(), core::ptr::null_mut());
    assert_eq!(
        arenas
            .next_cap
            .get(),
        expected_next_cap
    );

    let stored_cap = unsafe {
        current_ptr
            .as_ref()
            .get_capacity()
    };
    assert_eq!(
        arenas
            .next_cap
            .get(),
        stored_cap * 2
    );
}

#[test]
fn test_with_capacity_sets_current_and_next_cap() {
    let cap = 512;
    let mut base = Arena::with_capacity(cap, None);
    let expected_next_cap = base.get_capacity() * 2;
    base.dealloc();

    let arenas = Arenas::with_capacity(cap);
    assert_ne!(
        arenas
            .current
            .get()
            .as_ptr(),
        core::ptr::null_mut()
    );
    assert_eq!(
        arenas
            .next_cap
            .get(),
        expected_next_cap
    );
}

#[test]
fn test_with_layout_sets_current_and_next_cap() {
    let chunk_layout = Layout::from_size_align(1024, 16).unwrap();
    let mut base = Arena::with_layout(chunk_layout, None);
    let expected_next_cap = base.get_capacity() * 2;
    base.dealloc();

    let arenas = Arenas::with_layout(chunk_layout);
    assert_ne!(
        arenas
            .current
            .get()
            .as_ptr(),
        core::ptr::null_mut()
    );
    assert_eq!(
        arenas
            .next_cap
            .get(),
        expected_next_cap
    );
}

#[test]
fn test_current_points_to_distinct_heap_allocation() {
    let arenas = Arenas::new();
    let chunk_ptr = arenas
        .current
        .get()
        .as_ptr();
    let stack_addr = &arenas as *const _ as usize;

    assert_ne!(chunk_ptr as usize, stack_addr);
}

#[test]
fn test_drop_single_chunk() {
    let arenas = Arenas::new();
    drop(arenas);
}

#[test]
fn test_drop_linked_chain_of_chunks() {
    let first = Arenas::with_capacity(128);
    let first_chunk = first
        .current
        .get();

    // Build the chain forward: first -> second -> third.
    // `Arenas::drop` starts at `first` and follows `next`.
    let third_ptr = boxed_node(Arena::with_capacity(512, None));
    let second_ptr = boxed_node(Arena::with_capacity(256, Some(third_ptr)));
    unsafe {
        (*first_chunk.as_ptr()).next = Some(second_ptr);
    }

    // `first` would free `first_chunk`, and `chain` frees it too,
    // so forget `first` to avoid a double free.
    core::mem::forget(first);
    let chain = Arenas {
        first: Cell::new(first_chunk),
        current: Cell::new(third_ptr),
        next_cap: Cell::new(1024_usize),
    };

    drop(chain);
}

#[test]
fn test_multiple_controllers_have_distinct_allocations() {
    let controllers: Vec<Arenas> = (0..8)
        .map(|i| Arenas::with_capacity(64 * (i + 1)))
        .collect();
    let ptrs: Vec<usize> = controllers
        .iter()
        .map(|a| {
            a.current
                .get()
                .as_ptr() as usize
        })
        .collect();

    for i in 0..ptrs.len() {
        for j in (i + 1)..ptrs.len() {
            assert_ne!(ptrs[i], ptrs[j]);
        }
    }

    drop(controllers);
}

#[test]
fn test_post_reset_rewinds_current_to_first() {
    let mut arenas = Arenas::with_capacity(32);
    let first_ptr = arenas
        .first
        .get();

    for i in 0..20_i32 {
        let _ = arenas.alloc([i, i + 1, i + 2, i + 3]);
    }

    assert_ne!(
        arenas
            .current
            .get(),
        first_ptr
    );

    arenas.reset();
    assert_eq!(
        arenas
            .current
            .get(),
        first_ptr
    );
}

#[test]
fn test_post_reset_reuses_existing_chunks_without_growing() {
    let mut arenas = Arenas::with_capacity(32);

    for i in 0..20_i32 {
        let _ = arenas.alloc([i, i + 1, i + 2, i + 3]);
    }

    arenas.reset();
    let ptr_after_reset = arenas
        .current
        .get();

    let n: &mut i32 = arenas.alloc(10_i32);
    assert_eq!(*n, 10);
    *n = 25;
    assert_eq!(*n, 25);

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

    assert_eq!(
        arenas
            .current
            .get(),
        ptr_after_reset
    );
}

#[test]
fn test_post_reset_slice_and_alignment() {
    let mut arenas = Arenas::with_capacity(256);

    for i in 0..16_i32 {
        let _ = arenas.alloc([i, i + 1, i + 2, i + 3]);
    }

    arenas.reset();

    let _byte = arenas.alloc(7_u8);
    let slice: &mut [i32] = arenas.alloc_slice::<i32>(4);
    assert_eq!(slice.len(), 4);

    for (i, slot) in slice
        .iter_mut()
        .enumerate()
    {
        *slot = (i as i32 + 1) * 10;
    }
    assert_eq!(slice, &[10, 20, 30, 40]);

    let block_slice: &mut [AlignedBlock] = arenas.alloc_slice::<AlignedBlock>(2);
    assert_eq!(block_slice.len(), 2);
    assert_eq!((block_slice.as_ptr() as usize) % core::mem::align_of::<AlignedBlock>(), 0);
    block_slice[0] = AlignedBlock([1; 24]);
    block_slice[1] = AlignedBlock([2; 24]);
    assert_eq!(block_slice[0], AlignedBlock([1; 24]));
    assert_eq!(block_slice[1], AlignedBlock([2; 24]));

    let arr: &mut [AlignedItem; 2] = arenas.alloc([AlignedItem(10), AlignedItem(20)]);
    assert_eq!((arr.as_ptr() as usize) % core::mem::align_of::<AlignedItem>(), 0);
    assert_eq!(*arr, [AlignedItem(10), AlignedItem(20)]);
}

#[test]
fn test_post_reset_grows_across_chunks_again() {
    let mut arenas = Arenas::with_capacity(32);

    for i in 0..20_i32 {
        let base = i * 4;
        let arr: &mut [i32; 4] = arenas.alloc([base, base + 1, base + 2, base + 3]);
        assert_eq!(*arr, [base, base + 1, base + 2, base + 3]);
    }

    arenas.reset();
    let initial_ptr = arenas
        .current
        .get();

    for i in 0..20_i32 {
        let base = i * 4 + 100;
        let arr: &mut [i32; 4] = arenas.alloc([base, base + 1, base + 2, base + 3]);
        assert_eq!(*arr, [base, base + 1, base + 2, base + 3]);
    }

    assert_ne!(
        arenas
            .current
            .get(),
        initial_ptr
    );
}
