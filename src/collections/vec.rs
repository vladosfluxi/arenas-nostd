extern crate alloc as core_alloc;

use crate::Arenas;

use core::{
    cell::Cell,
    marker::PhantomData,
    mem,
    ptr,
    ptr::NonNull,
};

use core::ops::{
    Deref,
    DerefMut,
    Index,
    IndexMut,
};

use core::iter::{
    IntoIterator,
    Iterator,
};

pub struct Vec<'a, T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
    arenas: &'a Arenas,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Vec<'a, T> {
    //
    // INITIALIZATION FUNCTIONS
    //
    pub fn new_in(arena: &'a Arenas) -> Self {
        Self {
            ptr: NonNull::slice_from_raw_parts(NonNull::<T>::dangling(), 0).cast::<T>(),
            len: 0,
            cap: 0,
            arenas: arena,
            _marker: PhantomData,
        }
    }

    pub fn with_capacity_in(arena: &'a Arenas, cap: usize) -> Self {
        let ptr: NonNull<T> = if cap == 0 {
            NonNull::slice_from_raw_parts(NonNull::<T>::dangling(), 0).cast::<T>()
        } else {
            unsafe { NonNull::new_unchecked(arena.alloc_slice::<T>(cap)).cast::<T>() }
        };

        Self {
            ptr,
            len: 0,
            cap,
            arenas: arena,
            _marker: PhantomData,
        }
    }

    pub fn push(&mut self, value: T) {
        let len = self.len;
        let cap = self.cap;

        if cap == 0 || len == cap {
            self.grow()
        }

        unsafe {
            self.ptr
                .as_ptr()
                .add(len)
                .write(value);
        }

        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        let len = self.len;
        if len == 0 {
            return None;
        }
        self.len -= 1;
        unsafe {
            Some(
                self.ptr
                    .as_ptr()
                    .add(len - 1)
                    .read(),
            )
        }
    }

    fn grow(&mut self) {
        let cap = if self.cap == 0 {
            4
        } else {
            self.cap
                .saturating_mul(2)
        };

        let ptr = {
            self.arenas
                .alloc_slice::<T>(cap)
                .as_ptr()
                .cast::<T>()
                .cast_mut()
        };

        if self.len() > 0 && mem::size_of::<T>() != 0 {
            unsafe {
                ptr::copy_nonoverlapping(
                    self.ptr
                        .as_ptr(),
                    ptr,
                    self.len(),
                )
            }
        }

        self.ptr = unsafe { NonNull::new_unchecked(ptr) };
        self.cap = cap;
    }

    //
    // HELPER FUNCTIONS
    //
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<'a, T> Drop for Vec<'a, T> {
    fn drop(&mut self) {
        if core::mem::needs_drop::<T>() && self.len > 0 {
            unsafe {
                let slice = core::ptr::slice_from_raw_parts_mut(
                    self.ptr
                        .as_ptr(),
                    self.len,
                );
                core::ptr::drop_in_place(slice);
            }
        }
        self.len = 0;
    }
}

impl<'a, T> Index<usize> for Vec<'a, T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        if index + 1 > self.len() {
            panic!("Index: {} out of bounds", index);
        }

        unsafe {
            &*self
                .ptr
                .as_ptr()
                .add(index)
        }
    }
}
