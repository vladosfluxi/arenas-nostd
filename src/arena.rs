extern crate alloc as core_alloc;

use core::ptr::{
    self,
    NonNull,
    write,
    write_bytes,
};

use core::marker::PhantomData;

use core::cell::Cell;

use core::mem::{
    align_of,
    size_of,
};

use core::slice;

use core::mem::MaybeUninit;
use core_alloc::alloc::{
    Layout,
    LayoutError,
    alloc,
    dealloc,
    handle_alloc_error,
};

pub(crate) struct Arena {
    offset: Cell<usize>,
    cap: usize,
    layout: Layout,
    pub next: Option<NonNull<Arena>>,
    ptr_buffer: *mut u8,
    dirty: Cell<bool>,
}

impl Arena {
    // INITIALIZATION FUNCTIONS
    pub fn new(next: Option<NonNull<Arena>>) -> Self {
        Self::with_capacity(4096, next)
    }

    pub fn with_capacity(cap: usize, next: Option<NonNull<Arena>>) -> Self {
        if cap == 0 {
            return Self::new(None);
        }
        let layout = Layout::from_size_align(cap, 16).expect("Invalid layout");
        Self::with_layout(layout, next)
    }

    pub fn with_layout(layout: Layout, next: Option<NonNull<Arena>>) -> Self {
        let cap = layout.size();
        let raw_ptr = unsafe { alloc(layout) };

        if raw_ptr.is_null() {
            handle_alloc_error(layout)
        }

        Self {
            offset: Cell::new(0),
            cap,
            ptr_buffer: raw_ptr,
            layout,
            next,
            dirty: Cell::new(false),
        }
    }

    // ALLOCATION FUNCTIONS
    #[allow(clippy::mut_from_ref)]
    pub fn alloc_slice<'a, T>(&'a self, count: usize) -> NonNull<T> {
        let align = align_of::<T>();
        let size = size_of::<T>() * count;
        let offset = self
            .offset
            .get();

        let total_needed = self.calc_needed_cap(size, align);
        let dest_addr = self.calc_dest_addr(size, align);

        let dest_ptr = self
            .ptr_buffer
            .with_addr(dest_addr)
            .cast::<T>();

        let new_offset = offset
            .checked_add(total_needed)
            .expect("Arena offset overflow");

        unsafe {
            ptr::write_bytes(dest_ptr.cast::<u8>(), 0, size);
        }

        self.offset
            .set(new_offset);

        unsafe { NonNull::new_unchecked(dest_ptr) }
    }

    #[allow(clippy::mut_from_ref)]
    pub fn alloc<'a, T>(&'a self, value: T) -> NonNull<T> {
        let size = size_of::<T>();
        let align = align_of::<T>();
        let offset = self
            .offset
            .get();
        let total_needed = self.calc_needed_cap(size, align);
        let dest_addr = self.calc_dest_addr(size, align);

        let dest_ptr = self
            .ptr_buffer
            .with_addr(dest_addr)
            .cast::<T>();

        let new_offset = offset
            .checked_add(total_needed)
            .expect("Arena offset overflow");

        unsafe {
            ptr::write(dest_ptr, value);
        }

        self.offset
            .set(new_offset);

        unsafe { NonNull::new_unchecked(dest_ptr) }
    }

    pub fn alloc_layout<'a>(&'a self, layout: Layout) -> NonNull<u8> {
        let size = layout.size();
        let align = layout.align();
        let offset = self.get_offset();
        let total_needed = self.calc_needed_cap(size, align);
        let dest_addr = self.calc_dest_addr(size, align);

        // assert!(self.can_fit(size, align), "Arena out of capacity");
        let dest_ptr = self
            .ptr_buffer
            .with_addr(dest_addr)
            .cast::<u8>();

        let new_offset = offset
            .checked_add(total_needed)
            .expect("Arena offset overflow");

        self.offset
            .set(new_offset);

        unsafe { NonNull::new_unchecked(dest_ptr) }
    }

    // RESET & DEALLOC FUNCTIONS
    pub fn dealloc(&mut self) {
        if self.cap == 0
            || self
                .ptr_buffer
                .is_null()
        {
            return;
        }

        unsafe {
            dealloc(
                self.ptr_buffer
                    .cast::<u8>(),
                self.layout,
            );
            self.cap = 0;
            self.ptr_buffer = ptr::dangling_mut();
            self.set_dirty();
            self.offset
                .set(0);
        }
    }

    pub fn reset(&mut self) {
        self.offset
            .set(0);
    }

    #[inline]
    pub fn can_fit(&self, size: usize, align: usize) -> bool {
        let offset = self.get_offset();

        let total_needed = self.calc_needed_cap(size, align);

        total_needed.saturating_add(offset) <= self.cap
    }

    // CRATE HELPER FUNCTIONS
    pub fn set_dirty(&self) {
        self.dirty
            .set(true);
    }

    #[inline]
    pub fn is_dirty(&self) -> bool {
        self.dirty
            .get()
    }

    pub fn calc_needed_cap(&self, size: usize, align: usize) -> usize {
        let offset = self.get_offset();

        let current_addr = unsafe {
            self.ptr_buffer
                .add(offset)
                .addr()
        };

        let padding = (align - (current_addr % align)) % align;

        padding + size
    }

    fn calc_dest_addr(&self, size: usize, align: usize) -> usize {
        let offset = self.get_offset();

        let current_addr = unsafe {
            self.ptr_buffer
                .add(offset)
                .addr()
        };

        let padding = (align - (current_addr % align)) % align;

        current_addr + padding
    }

    // USER HELPER FUNCTIONS
    pub fn get_capacity(&self) -> usize {
        self.cap
    }

    pub fn get_offset(&self) -> usize {
        self.offset
            .get()
    }

    pub fn allocated_bytes(&self) -> usize {
        self.offset
            .get()
    }

    pub fn chunk_fill_ratio(&self) -> f32 {
        let offset = self.get_offset() as f32;
        let cap = self.cap as f32;
        offset / cap * 100.0
    }

    pub fn remaining_capacity(&self) -> usize {
        self.cap
            - self
                .offset
                .get()
    }
}
