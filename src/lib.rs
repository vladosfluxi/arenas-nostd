#![allow(dead_code)]
#![allow(unused_imports)]
#![no_std]
pub mod arena;

extern crate alloc as core_alloc;

use crate::arena::{
    AllocError,
    AllocError::SizeOverflow,
    Arena,
};

use core_alloc::alloc::{
    alloc,
    dealloc,
    handle_alloc_error,
    realloc,
};

use core::{
    alloc::Layout,
    fmt::Pointer,
    ptr::NonNull,
};

use core::mem;

use core::cell::Cell;

pub struct Arenas {
    pub first: Cell<NonNull<Arena>>,
    pub current: Cell<NonNull<Arena>>,
    pub next_cap: Cell<usize>,
}

impl Arenas {
    pub fn new() -> Self {
        Self::with_capacity(4096)
    }

    pub fn with_capacity(cap: usize) -> Self {
        let layout = Layout::array::<u8>(cap).unwrap();
        Self::with_layout(layout)
    }

    pub fn with_layout(layout: Layout) -> Self {
        let mut arena = Arena::with_layout(layout, None);
        let layout = Layout::new::<Arena>();
        let next_cap = arena.get_capacity() * 2;

        let raw = unsafe { alloc(layout) };
        let current = match NonNull::new(raw.cast::<Arena>()) {
            Some(ptr) => ptr,
            None => handle_alloc_error(layout),
        };

        unsafe {
            current
                .as_ptr()
                .write(arena);
        }

        Self {
            first: Cell::new(current),
            current: Cell::new(current),
            next_cap: Cell::new(next_cap),
        }
    }

    pub fn alloc<'a, T>(&self, value: T) -> &'a mut T {
        let size = mem::size_of::<T>();
        let align = mem::align_of::<T>();

        let mut current = unsafe {
            self.current
                .get()
                .as_ref()
        };
        if !current.can_fit(size, align) {
            self.next_chunk(size, align);

            current = unsafe {
                self.current
                    .get()
                    .as_ref()
            };
            current.set_dirty();
        }

        // if current
        //     .try_alloc(size, align)
        //     .is_err()
        // {
        //     let cap = self
        //         .next_cap
        //         .get();
        //     let next_size = Self::calculate_next_chunk_size(cap, size, align);
        //
        //     self.next_cap
        //         .set(next_size);
        //     self.add_chunk();
        //
        //     current = unsafe {
        //         self.current
        //             .get()
        //             .as_ref()
        //     };
        //
        //     current.set_dirty();
        // }

        current.alloc(value)
    }

    fn calculate_next_chunk_size(cap: usize, size: usize, align: usize) -> usize {
        let worst_case = (align - 1).saturating_add(size);
        cap.max(worst_case)
    }

    pub fn alloc_slice<'a, T>(&self, count: usize) -> &'a mut [T] {
        let mut current = unsafe {
            self.current
                .get()
                .as_ref()
        };

        let size = mem::size_of::<T>() * count;
        let align = align_of::<T>();

        if !current.can_fit(size, align) {
            self.next_chunk(size, align);

            current = unsafe {
                self.current
                    .get()
                    .as_ref()
            };
            current.set_dirty();
        }

        current.alloc_slice(count)
    }

    fn next_chunk(&self, size: usize, align: usize) {
        let start = self
            .current
            .get();
        let mut ptr = start;

        loop {
            let next_opt = unsafe {
                ptr.as_ref()
                    .next
            };
            match next_opt {
                Some(next) if next.as_ptr() == start.as_ptr() => break,
                Some(next) => {
                    if unsafe {
                        next.as_ref()
                            .can_fit(size, align)
                    } {
                        self.current
                            .set(next);
                        return;
                    }
                    ptr = next;
                }
                None => break,
            }
        }

        let cap = Self::calculate_next_chunk_size(
            self.next_cap
                .get(),
            size,
            align,
        );
        self.next_cap
            .set(cap);
        self.add_chunk();
    }

    fn add_chunk(&self) {
        let capacity = self
            .next_cap
            .get();
        let arena = Arena::with_capacity(
            capacity,
            Some(
                self.current
                    .get(),
            ),
        );
        let layout = Layout::new::<Arena>();

        let raw = unsafe { alloc(layout) };

        let ptr = match NonNull::new(raw.cast::<Arena>()) {
            Some(ptr) => ptr,
            None => handle_alloc_error(layout),
        };

        unsafe {
            ptr.as_ptr()
                .write(arena);
        }

        unsafe {
            self.current
                .get()
                .as_mut()
                .next = Some(ptr)
        }

        self.current
            .set(ptr);

        unsafe {
            self.current
                .get()
                .as_mut()
                .next = Some(
                self.first
                    .get(),
            )
        }

        self.next_cap
            .set(capacity.saturating_mul(2));
    }

    pub fn reset(&mut self) {
        let first_ptr: NonNull<Arena> = self
            .first
            .get();
        let mut current_ptr = first_ptr;

        loop {
            let next_ptr = unsafe {
                let chunk: &mut Arena = &mut *current_ptr.as_ptr();
                chunk.reset();
                chunk.next
            };

            match next_ptr {
                Some(next) if next.as_ptr() != first_ptr.as_ptr() => {
                    current_ptr = next;
                }
                _ => break,
            }
        }

        self.current
            .set(first_ptr);
    }
}

impl Drop for Arenas {
    fn drop(&mut self) {
        let first_ptr: NonNull<Arena> = self
            .first
            .get();
        let mut current_ptr = first_ptr;
        let node_layout = Layout::new::<Arena>();

        loop {
            let next_ptr = unsafe {
                let chunk: &mut Arena = &mut *current_ptr.as_ptr();
                let next = chunk.next;
                chunk.dealloc();
                dealloc(
                    current_ptr
                        .as_ptr()
                        .cast::<u8>(),
                    node_layout,
                );
                next
            };

            match next_ptr {
                Some(next) if next.as_ptr() != first_ptr.as_ptr() => {
                    current_ptr = next;
                }
                _ => break,
            }
        }
    }
}
