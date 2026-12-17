extern crate alloc as core_alloc;

use crate::Arenas;

use core::{
    marker::PhantomData,
    mem,
    ptr,
    ptr::NonNull,
};

pub struct Vec<'a, T: Sized> {
    ptr: NonNull<[T]>,
    len: usize,
    cap: usize,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Vec<'a, T> {
    //
    // INITIALIZATION FUNCTIONS
    //
    pub fn new_in(arena: &Arenas) -> Self {
        Self {
            ptr: NonNull::slice_from_raw_parts(NonNull::<T>::dangling(), 0),
            len: 0,
            cap: 0,
            _marker: PhantomData,
        }
    }

    pub fn with_capacity_in(arena: &Arenas, cap: usize) -> Self {
        let ptr = if cap == 0 {
            NonNull::slice_from_raw_parts(NonNull::<T>::dangling(), 0)
        } else {
            unsafe { NonNull::new_unchecked(arena.alloc_slice(cap)) }
        };

        Self {
            ptr,
            len: 0,
            cap,
            _marker: PhantomData,
        }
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
}
