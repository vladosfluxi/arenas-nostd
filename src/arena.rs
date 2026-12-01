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

pub struct Arena {
    offset: Cell<usize>,
    cap: usize,
    layout: Layout,
    pub next: Option<NonNull<Arena>>,
    ptr_buffer: *mut u8,
    dirty: Cell<bool>,
}

impl Arena {
    pub fn get_capacity(&self) -> usize {
        self.cap
    }

    pub fn get_offset(&self) -> usize {
        self.offset
            .get()
    }

    pub fn calc_needed_cap(&self, size: usize, align: usize) -> usize {
        let offset = self.get_offset();

        let current_addr = unsafe {
            self.ptr_buffer
                .add(offset) as usize
        };

        let padding = (align - (current_addr % align)) % align;

        padding + size
    }

    fn calc_dest_addr(&self, size: usize, align: usize) -> usize {
        let offset = self.get_offset();

        let current_addr = unsafe {
            self.ptr_buffer
                .add(offset) as usize
        };

        let padding = (align - (current_addr % align)) % align;

        current_addr + padding
    }

    pub fn new(next: Option<NonNull<Arena>>) -> Self {
        Self::with_capacity(4096, next)
    }

    pub fn with_capacity(cap: usize, next: Option<NonNull<Arena>>) -> Self {
        let layout = Layout::array::<u8>(cap).unwrap();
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

    pub fn alloc_slice<'a, T>(&'a self, count: usize) -> &'a mut [T] {
        let align = align_of::<T>();
        let size = size_of::<T>() * count;
        let offset = self
            .offset
            .get();

        let total_needed = self.calc_needed_cap(size, align);
        let dest_addr = self.calc_dest_addr(size, align);

        let dest_ptr = dest_addr as *mut T;

        self.offset
            .set(offset + total_needed);

        unsafe { slice::from_raw_parts_mut(dest_ptr, count) }
    }
    #[inline]
    pub fn try_alloc(&self, size: usize, align: usize) -> Result<(), AllocError> {
        let cap = self.cap;
        let offset = self
            .offset
            .get();

        // let (total_needed, _) = self.calculate_totalneeded_destaddr(size, align);
        let total_needed = self.calc_needed_cap(size, align);

        if total_needed + offset > cap {
            return Err(AllocError::OutOfMemory);
        }

        Ok(())
    }

    pub fn alloc<'a, T>(&'a self, value: T) -> &'a mut T {
        let size = size_of::<T>();
        let align = align_of::<T>();
        let current_offset = self
            .offset
            .get();
        let total_needed = self.calc_needed_cap(size, align);
        let dest_addr = self.calc_dest_addr(size, align);
        let dest_ptr = dest_addr as *mut T;

        unsafe {
            ptr::write(dest_ptr, value);
        }

        self.offset
            .set(current_offset + total_needed);

        unsafe { &mut *dest_ptr }
    }

    pub fn dealloc(&self) {
        unsafe {
            dealloc(self.ptr_buffer, self.layout);
        }
    }

    pub fn reset(&mut self) {
        self.offset
            .set(0);
    }

    pub fn can_fit<T>(&self, size: usize, align: usize) -> bool {
        let cap = self.cap;

        let offset = self
            .offset
            .get();

        let total_needed = self.calc_needed_cap(size, align);

        total_needed + offset <= cap
    }

    pub fn allocated_bytes(&self) -> usize {
        self.offset
            .get()
    }

    pub fn remaining_capacity(&self) -> usize {
        self.cap
            - self
                .offset
                .get()
    }

    pub fn set_dirty(&self) {
        self.dirty
            .set(true);
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
            .get()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllocError {
    OutOfMemory,
    SizeOverflow,
}
