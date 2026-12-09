use arenas_nostd::Arenas;
use core::sync::atomic::{
    AtomicUsize,
    Ordering,
};

use std::vec::Vec;

#[derive(Debug, PartialEq)]
struct ClonedItem {
    id: u32,
    clones_seen: u32,
}

static CLONE_CALLS: AtomicUsize = AtomicUsize::new(0);

impl Clone for ClonedItem {
    fn clone(&self) -> Self {
        CLONE_CALLS.fetch_add(1, Ordering::Relaxed);
        Self {
            id: self.id,
            clones_seen: self.clones_seen + 1,
        }
    }
}

#[test]
fn alloc_slice_clone_calls_clone_and_does_not_move_source() {
    CLONE_CALLS.store(0, Ordering::Relaxed);
    let arenas = Arenas::with_capacity(256);

    let src = [
        ClonedItem {
            id: 1,
            clones_seen: 0,
        },
        ClonedItem {
            id: 2,
            clones_seen: 0,
        },
        ClonedItem {
            id: 3,
            clones_seen: 0,
        },
    ];

    let dst = arenas.alloc_slice_clone(&src);

    assert_eq!(CLONE_CALLS.load(Ordering::Relaxed), src.len());
    assert_eq!(dst.len(), src.len());
    assert_eq!(
        dst[0],
        ClonedItem {
            id: 1,
            clones_seen: 1
        }
    );
    assert_eq!(
        dst[1],
        ClonedItem {
            id: 2,
            clones_seen: 1
        }
    );
    assert_eq!(
        dst[2],
        ClonedItem {
            id: 3,
            clones_seen: 1
        }
    );

    // Original source slice remains intact and unmutated.
    assert_eq!(
        src[0],
        ClonedItem {
            id: 1,
            clones_seen: 0
        }
    );
    dst[0].id = 99;
    assert_eq!(src[0].id, 1);
    assert_eq!(dst[0].id, 99);
}

#[test]
fn alloc_slice_clone_empty_slice() {
    CLONE_CALLS.store(0, Ordering::Relaxed);
    let arenas = Arenas::with_capacity(128);
    let empty: &[ClonedItem] = &[];

    let dst = arenas.alloc_slice_clone(empty);

    assert!(dst.is_empty());
    assert_eq!(dst.len(), 0);
    assert_eq!(CLONE_CALLS.load(Ordering::Relaxed), 0);
}

#[test]
fn alloc_slice_clone_spills_to_new_chunk_when_needed() {
    let arenas = Arenas::with_capacity(64);
    let initial_chunks = arenas.chunk_count();
    let initial_cap = arenas.total_capacity();

    let src: Vec<Vec<u8>> = (0..8_u8)
        .map(|i| vec![i; 16])
        .collect();
    let dst = arenas.alloc_slice_clone(&src);

    assert_eq!(dst.len(), src.len());
    for (i, item) in dst
        .iter()
        .enumerate()
    {
        assert_eq!(item.as_slice(), src[i].as_slice());
        assert_ne!(item.as_ptr(), src[i].as_ptr());
    }

    assert!(arenas.chunk_count() > initial_chunks);
    assert!(arenas.total_capacity() > initial_cap);
}

#[test]
fn alloc_slice_clone_works_after_reset() {
    let mut arenas = Arenas::with_capacity(256);

    let first_src = [
        ClonedItem {
            id: 10,
            clones_seen: 0,
        },
        ClonedItem {
            id: 20,
            clones_seen: 0,
        },
    ];
    let _first_dst = arenas.alloc_slice_clone(&first_src);

    arenas.reset();

    let second_src = [
        ClonedItem {
            id: 30,
            clones_seen: 0,
        },
        ClonedItem {
            id: 40,
            clones_seen: 0,
        },
    ];
    let second_dst = arenas.alloc_slice_clone(&second_src);

    assert_eq!(second_dst.len(), 2);
    assert_eq!(second_dst[0].id, 30);
    assert_eq!(second_dst[1].id, 40);
}
