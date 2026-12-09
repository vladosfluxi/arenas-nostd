use arenas_nostd::Arenas;
use std::vec::Vec;

#[test]
fn alloc_slice_copy_copies_elements_and_returns_independent_slice() {
    let arenas = Arenas::with_capacity(256);
    let src = [10_u32, 20, 30, 40];

    let dst = arenas.alloc_slice_copy(&src);
    assert_eq!(dst, &src);

    dst[0] = 999;
    assert_eq!(src[0], 10);
    assert_eq!(dst[0], 999);
}

#[test]
fn alloc_slice_copy_empty_slice() {
    let arenas = Arenas::with_capacity(128);
    let empty: &[i64] = &[];

    let dst = arenas.alloc_slice_copy(empty);
    assert_eq!(dst.len(), 0);
    assert!(dst.is_empty());
}

#[test]
fn alloc_slice_copy_spills_to_new_chunk_when_needed() {
    let arenas = Arenas::with_capacity(64);
    let initial_chunks = arenas.chunk_count();
    let initial_cap = arenas.total_capacity();

    let large: Vec<u64> = (0..64).collect();
    let copied = arenas.alloc_slice_copy(&large);

    assert_eq!(copied, large.as_slice());
    assert!(arenas.chunk_count() > initial_chunks);
    assert!(arenas.total_capacity() > initial_cap);
}

#[test]
fn alloc_slice_copy_works_after_reset() {
    let mut arenas = Arenas::with_capacity(256);
    let first_src = [1_u16, 2, 3, 4];
    let _first_dst = arenas.alloc_slice_copy(&first_src);

    arenas.reset();

    let second_src = [5_u16, 6, 7, 8];
    let second_dst = arenas.alloc_slice_copy(&second_src);
    assert_eq!(second_dst, &second_src);
}
