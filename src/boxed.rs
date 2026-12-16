use crate::Arenas;
use core::{
    borrow::{
        Borrow,
        BorrowMut,
    },
    marker::PhantomData,
    ptr::NonNull,
};

use core::hash::{
    Hash,
    Hasher,
};

use core::ptr;

use core::mem;

use core::fmt;

use core::ops::{
    Deref,
    DerefMut,
};

use core::cmp::{
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
};

pub struct Box<'a, T: ?Sized> {
    ptr: NonNull<T>,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Box<'a, T> {
    pub fn new_in(arenas: &'a Arenas, value: T) -> Self {
        Box {
            ptr: arenas
                .alloc(value)
                .into(),
            _marker: PhantomData,
        }
    }

    pub unsafe fn from_raw(value: *mut T) -> Self {
        unsafe {
            Box {
                ptr: NonNull::new_unchecked(value),
                _marker: PhantomData,
            }
        }
    }

    pub unsafe fn as_ptr(&self) -> *const T {
        self.ptr
            .as_ptr()
            .cast_const()
    }

    pub unsafe fn as_ptr_mut(&self) -> *mut T {
        self.ptr
            .as_ptr()
    }

    pub fn into_inner(self) -> T {
        let value = unsafe {
            ptr::read(
                self.ptr
                    .as_ptr(),
            )
        };

        mem::forget(self);
        value
    }

    pub fn into_raw(self) -> *mut T {
        let value = {
            self.ptr
                .as_ptr()
        };
        mem::forget(self);
        value
    }

    pub fn leak(self) -> &'a mut T {
        let value = unsafe {
            &mut *self
                .ptr
                .as_ptr()
        };

        mem::forget(self);
        value
    }
}

impl<'a, T: ?Sized> Drop for Box<'a, T> {
    fn drop(&mut self) {
        unsafe {
            ptr::drop_in_place(
                self.ptr
                    .as_ptr(),
            )
        }
    }
}

impl<'a, T: ?Sized> Deref for Box<'a, T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &Self::Target {
        unsafe {
            self.ptr
                .as_ref()
        }
    }
}

impl<'a, T: ?Sized> DerefMut for Box<'a, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe {
            self.ptr
                .as_mut()
        }
    }
}

impl<'a, T: ?Sized> AsRef<T> for Box<'a, T> {
    #[inline]
    fn as_ref(&self) -> &T {
        unsafe {
            self.ptr
                .as_ref()
        }
    }
}

impl<'a, T: ?Sized> AsMut<T> for Box<'a, T> {
    #[inline]
    fn as_mut(&mut self) -> &mut T {
        unsafe {
            self.ptr
                .as_mut()
        }
    }
}

impl<'a, 'b, T: ?Sized + PartialEq> PartialEq<Box<'b, T>> for Box<'a, T> {
    #[inline]
    fn eq(&self, other: &Box<'b, T>) -> bool {
        unsafe {
            PartialEq::eq(
                &*self
                    .ptr
                    .as_ptr(),
                &*other
                    .ptr
                    .as_ptr(),
            )
        }
    }
    #[inline]
    fn ne(&self, other: &Box<'b, T>) -> bool {
        unsafe {
            PartialEq::ne(
                &*self
                    .ptr
                    .as_ptr(),
                &*other
                    .ptr
                    .as_ptr(),
            )
        }
    }
}

impl<'a, T: ?Sized + Eq> Eq for Box<'a, T> {
}

impl<'a, 'b, T: ?Sized + PartialOrd> PartialOrd<Box<'b, T>> for Box<'a, T> {
    #[inline]
    fn partial_cmp(&self, other: &Box<'b, T>) -> Option<core::cmp::Ordering> {
        unsafe {
            PartialOrd::partial_cmp(
                &*self
                    .ptr
                    .as_ptr(),
                &*other
                    .ptr
                    .as_ptr(),
            )
        }
    }
    #[inline]
    fn lt(&self, other: &Box<'b, T>) -> bool {
        unsafe {
            PartialOrd::lt(
                &*self
                    .ptr
                    .as_ptr(),
                &*other
                    .ptr
                    .as_ptr(),
            )
        }
    }
    #[inline]
    fn le(&self, other: &Box<'b, T>) -> bool {
        unsafe {
            PartialOrd::le(
                &*self
                    .ptr
                    .as_ptr(),
                &*other
                    .ptr
                    .as_ptr(),
            )
        }
    }
    #[inline]
    fn gt(&self, other: &Box<'b, T>) -> bool {
        unsafe {
            PartialOrd::gt(
                &*self
                    .ptr
                    .as_ptr(),
                &*other
                    .ptr
                    .as_ptr(),
            )
        }
    }
    #[inline]
    fn ge(&self, other: &Box<'b, T>) -> bool {
        unsafe {
            PartialOrd::ge(
                &*self
                    .ptr
                    .as_ptr(),
                &*other
                    .ptr
                    .as_ptr(),
            )
        }
    }
}

impl<'a, T: ?Sized + Ord> Ord for Box<'a, T> {
    #[inline]
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        unsafe {
            Ord::cmp(
                self.ptr
                    .as_ref(),
                other
                    .ptr
                    .as_ref(),
            )
        }
    }
}

impl<'a, T: ?Sized> Borrow<T> for Box<'a, T> {
    #[inline]
    fn borrow(&self) -> &T {
        unsafe {
            self.ptr
                .as_ref()
        }
    }
}

impl<'a, T: ?Sized> BorrowMut<T> for Box<'a, T> {
    #[inline]
    fn borrow_mut(&mut self) -> &mut T {
        unsafe {
            self.ptr
                .as_mut()
        }
    }
}

impl<'a, T: ?Sized + fmt::Display> fmt::Display for Box<'a, T> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        unsafe {
            fmt::Display::fmt(
                self.ptr
                    .as_ref(),
                f,
            )
        }
    }
}

impl<'a, T: ?Sized + fmt::Debug> fmt::Debug for Box<'a, T> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        unsafe {
            fmt::Debug::fmt(
                &self
                    .ptr
                    .as_ref(),
                f,
            )
        }
    }
}

impl<'a, T: ?Sized + Hash> Hash for Box<'a, T> {
    #[inline]
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        unsafe {
            Hash::hash(
                self.ptr
                    .as_ref(),
                state,
            )
        }
    }
}

impl<'a, T: ?Sized + Hasher> Hasher for Box<'a, T> {
    #[inline]
    fn finish(&self) -> u64 {
        unsafe {
            self.ptr
                .as_ref()
                .finish()
        }
    }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        unsafe {
            self.ptr
                .as_mut()
                .write(bytes)
        }
    }

    #[inline]
    fn write_u8(&mut self, i: u8) {
        unsafe {
            self.ptr
                .as_mut()
                .write_u8(i);
        }
    }
    #[inline]
    fn write_u16(&mut self, i: u16) {
        unsafe {
            self.ptr
                .as_mut()
                .write_u16(i)
        }
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        unsafe {
            self.ptr
                .as_mut()
                .write_u32(i)
        }
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        unsafe {
            self.ptr
                .as_mut()
                .write_u64(i)
        }
    }

    #[inline]
    fn write_u128(&mut self, i: u128) {
        unsafe {
            self.ptr
                .as_mut()
                .write_u128(i)
        }
    }

    #[inline]
    fn write_usize(&mut self, i: usize) {
        unsafe {
            self.ptr
                .as_mut()
                .write_usize(i)
        }
    }

    #[inline]
    fn write_i8(&mut self, i: i8) {
        unsafe {
            self.ptr
                .as_mut()
                .write_i8(i)
        }
    }

    #[inline]
    fn write_i16(&mut self, i: i16) {
        unsafe {
            self.ptr
                .as_mut()
                .write_i16(i)
        }
    }

    #[inline]
    fn write_i32(&mut self, i: i32) {
        unsafe {
            self.ptr
                .as_mut()
                .write_i32(i)
        }
    }

    #[inline]
    fn write_i64(&mut self, i: i64) {
        unsafe {
            self.ptr
                .as_mut()
                .write_i64(i)
        }
    }

    #[inline]
    fn write_i128(&mut self, i: i128) {
        unsafe {
            self.ptr
                .as_mut()
                .write_i128(i)
        }
    }
    #[inline]
    fn write_isize(&mut self, i: isize) {
        unsafe {
            self.ptr
                .as_mut()
                .write_isize(i)
        }
    }
}
