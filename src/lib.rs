#![allow(unused_imports)]
#![no_std]

mod test_suite;

mod arena;

#[cfg(feature = "boxed")]
pub mod boxed;

#[cfg(feature = "collections")]
pub mod collections;

extern crate alloc as core_alloc;

use crate::arena::Arena;

use core_alloc::alloc::{
    alloc,
    dealloc,
    handle_alloc_error,
};

use core::{
    alloc::Layout,
    ptr::NonNull,
};

use core::ptr;

use core::mem;

use core::slice;

use core::cell::Cell;

pub struct Arenas {
    first: Cell<NonNull<Arena>>,
    current: Cell<NonNull<Arena>>,
    next_cap: Cell<usize>,
}

impl Arenas {
    //
    // INITIALIZATION FUNCTIONS
    //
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

    //
    // ALLOCATION FUNCTIONS
    //
    pub fn alloc<'a, T>(&'a self, value: T) -> &'a mut T {
        let size = mem::size_of::<T>();
        let align = mem::align_of::<T>();

        let mut current = self.get_current();

        if !current.can_fit(size, align) {
            self.next_chunk(size, align);

            current = self.get_current();
            current.set_dirty();
        }

        unsafe {
            current
                .alloc(value)
                .as_mut()
        }
    }

    pub fn alloc_using_layout<'a, T>(&'a self, value: T) -> &'a mut T {
        let size = size_of::<T>();
        let align = align_of::<T>();
        let layout = Layout::new::<T>();

        let mut current = self.get_current();

        if !current.can_fit(size, align) {
            self.next_chunk(size, align);
            current = self.get_current();
            current.set_dirty();
        }

        unsafe {
            let ptr = current
                .alloc_layout(layout)
                .cast::<T>()
                .as_ptr();
            ptr.write(value);
            ptr.as_mut_unchecked()
        }
    }

    pub fn alloc_slice<'a, T>(&'a self, count: usize) -> &'a mut [T] {
        let mut current = self.get_current();

        let size = size_of::<T>().saturating_mul(count);
        let align = align_of::<T>();

        if !current.can_fit(size, align) {
            self.next_chunk(size, align);
            current = self.get_current();

            current.set_dirty();
        }

        unsafe {
            slice::from_raw_parts_mut(
                current
                    .alloc_slice(count)
                    .as_ptr(),
                count,
            )
        }
    }

    pub fn alloc_slice_using_layout<'a, T>(&'a self, count: usize) -> &'a mut [T] {
        let size = size_of::<T>().saturating_mul(count);
        let align = align_of::<T>();
        let mut current = self.get_current();

        if !current.can_fit(size, align) {
            self.next_chunk(size, align);
            current = self.get_current();
            current.set_dirty();
        }

        let layout = Layout::array::<T>(count).unwrap();

        let ptr = current.alloc_layout(layout);

        unsafe {
            ptr::write_bytes(ptr.as_ptr(), 0, size);

            slice::from_raw_parts_mut(
                ptr.as_ptr()
                    .cast::<T>(),
                count,
            )
        }
    }

    pub fn alloc_slice_clone<'a, T: Clone>(&'a self, val: &[T]) -> &'a mut [T] {
        let size = mem::size_of::<T>().saturating_mul(val.len());
        let align = mem::align_of::<T>();

        let mut current = self.get_current();

        if !current.can_fit(size, align) {
            self.next_chunk(size, align);
            current = self.get_current();
            current.set_dirty();
        }

        let ptr = current.alloc_slice(val.len());
        let base: *mut T = ptr.as_ptr();

        for (i, item) in val
            .iter()
            .enumerate()
        {
            unsafe {
                base.add(i)
                    .write(item.clone())
            }
        }
        unsafe { slice::from_raw_parts_mut(ptr.as_ptr(), val.len()) }
    }

    pub fn alloc_slice_copy<'a, T: Copy>(&'a self, val: &[T]) -> &'a mut [T] {
        let size = mem::size_of::<T>().saturating_mul(val.len());
        let align = mem::align_of::<T>();

        let mut current = self.get_current();

        if !current.can_fit(size, align) {
            self.next_chunk(size, align);
            current = self.get_current();
            current.set_dirty();
        }

        let ptr: *mut T = current
            .alloc_slice(val.len())
            .as_ptr();

        let out: &mut [T] = unsafe {
            ptr::copy_nonoverlapping(val.as_ptr(), ptr, val.len());
            slice::from_raw_parts_mut(ptr, val.len())
        };
        out
    }

    pub fn alloc_layout<'a>(&'a self, layout: Layout) -> NonNull<u8> {
        let size = layout.size();
        let align = layout.align();

        let mut current = self.get_current();

        if !current.can_fit(size, align) {
            self.next_chunk(size, align);

            current = self.get_current();

            current.set_dirty();
        }
        unsafe { current.alloc_layout(layout) }
    }

    //
    // CHUNK SWITCHING FUNCTIONS
    //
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
        let arena = Arena::with_capacity(capacity, None);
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

        let mut tail = self
            .current
            .get();

        unsafe {
            while let Some(next) = tail
                .as_ref()
                .next
            {
                tail = next;
            }
            tail.as_mut()
                .next = Some(ptr)
        }

        self.current
            .set(ptr);

        self.next_cap
            .set(capacity.saturating_mul(2));
    }

    fn get_current(&self) -> &Arena {
        unsafe {
            self.current
                .get()
                .as_ref()
        }
    }

    //
    // ARENA RESET
    //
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
                Some(next) => {
                    current_ptr = next;
                }
                None => break,
            }
        }

        self.current
            .set(first_ptr);
    }

    //
    // USER HELPER FUNCS
    //
    pub fn chunk_count(&self) -> usize {
        let mut count: usize = 0;

        let mut current = unsafe {
            self.first
                .get()
                .as_ref()
        };

        loop {
            count += 1;

            match current.next {
                Some(next) => current = unsafe { next.as_ref() },
                None => break,
            }
        }
        count
    }

    pub fn fill_ratio(&self) -> f32 {
        let first = unsafe {
            self.first
                .get()
                .as_ref()
        };
        let mut current = first;
        let mut count: f32 = 0.0;
        let mut sum: f32 = 0.0;

        loop {
            count += 1.0;
            sum += current.chunk_fill_ratio();

            match current.next {
                Some(next) => current = unsafe { next.as_ref() },
                None => break,
            }
        }

        sum / count
    }

    pub fn allocated_bytes(&self) -> usize {
        let mut sum: usize = 0;
        let mut current = unsafe {
            self.first
                .get()
                .as_ref()
        };

        loop {
            sum += current.allocated_bytes();
            match current.next {
                Some(next) => unsafe { current = next.as_ref() },
                None => break,
            }
        }

        sum
    }

    pub fn total_capacity(&self) -> usize {
        let mut sum: usize = 0;
        let mut current = unsafe {
            self.first
                .get()
                .as_ref()
        };

        loop {
            sum += current.get_capacity();
            match current.next {
                Some(next) => current = unsafe { next.as_ref() },
                None => {
                    break;
                }
            }
        }

        sum
    }

    //
    // HELPER FUNCTIONS
    //
    fn calculate_next_chunk_size(cap: usize, size: usize, align: usize) -> usize {
        let worst_case = (align.saturating_sub(1)).saturating_add(size);
        cap.max(worst_case)
    }
}

//
// RAII CLEANUP
//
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
                Some(next) => {
                    current_ptr = next;
                }
                None => break,
            }
        }
    }
}

impl Default for Arenas {
    fn default() -> Self {
        Self::new()
    }
}
