use std::{
    mem::{ManuallyDrop, MaybeUninit},
    ops::{Deref, DerefMut},
    slice::{from_raw_parts, from_raw_parts_mut},
};

use crate::*;

pub struct GenericArray<T, N: ArrayLength>(N::ArrayType<T>);

pub trait ArrayLength: Unsigned {
    type ArrayType<T>;
}

impl ArrayLength for UTerm {
    type ArrayType<T> = ();
}

impl<U: ArrayLength> ArrayLength for UInt<U, B0> {
    type ArrayType<T> = (U::ArrayType<T>, U::ArrayType<T>);
}

impl<U: ArrayLength> ArrayLength for UInt<U, B1> {
    type ArrayType<T> = (U::ArrayType<T>, U::ArrayType<T>, T);
}

impl<T, N: ArrayLength> Deref for GenericArray<T, N> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        unsafe { from_raw_parts(self as *const Self as *const T, N::USIZE) }
    }
}

impl<T, N: ArrayLength> DerefMut for GenericArray<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        unsafe { from_raw_parts_mut(self as *mut Self as *mut T, N::USIZE) }
    }
}

impl<T, N: ArrayLength> GenericArray<T, N> {
    pub fn new_uninit() -> GenericArray<MaybeUninit<T>, N> {
        unsafe { MaybeUninit::uninit().assume_init() }
    }

    pub fn from_array<const LEN: usize>(arr: [T; LEN]) -> Self {
        if LEN != N::USIZE {
            panic!("LEN MISMATCH");
        }

        unsafe { better_transmute(arr) }
    }

    pub fn as_slice(&self) -> &[T] {
        self
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self
    }

    // pub fn map<F, U>(self, f: F) -> GenericArray<U, N>
    // where
    //     F: FnMut(T) -> U,
    // {
    //     // TODO: Implement a drop guard

    //     let new_arr = GenericArray::new_uninit();

    //     for (i, val) in (&**self).iter().enumerate() {
    //         new_arr[i].write(f(val));
    //     }

    //     unsafe {
    //         new_arr.assume_init()
    //     }
    // }
}

impl<T, N: ArrayLength> GenericArray<MaybeUninit<T>, N> {
    pub unsafe fn assume_init(self) -> GenericArray<T, N> {
        unsafe { better_transmute(self) }
    }
}

impl<T: Clone, N: ArrayLength> Clone for GenericArray<T, N> {
    fn clone(&self) -> Self {
        // TODO: Implement a drop guard

        let mut new_arr = Self::new_uninit();

        for (i, val) in (&**self).iter().enumerate() {
            new_arr[i].write(val.clone());
        }

        unsafe { new_arr.assume_init() }
    }
}

impl<T: Copy, N: ArrayLength> Copy for GenericArray<T, N> where N::ArrayType<T>: Copy {}

// transmute() cannot transmute between types of different sizes, or dependently-sized types
// and transmute_unchecked() is intrinsic (unusable in stable).
// This function bypasses this restriction
unsafe fn better_transmute<A, B>(val: A) -> B {
    union Both<A, B> {
        old: ManuallyDrop<A>,
        new: ManuallyDrop<B>,
    }

    let both = Both {
        old: ManuallyDrop::new(val),
    };

    ManuallyDrop::into_inner(unsafe { both.new })
}

pub fn from_elem<T: Clone, N: ArrayLength>(val: T) -> GenericArray<T, N> {
    // TODO: Implement a drop guard

    let mut new_arr = GenericArray::new_uninit();

    for i in 0..N::USIZE {
        new_arr[i].write(val.clone());
    }

    unsafe { new_arr.assume_init() }
}

pub fn from_elem_copy<T: Copy, N: ArrayLength>(val: T) -> GenericArray<T, N> {
    let mut new_arr = GenericArray::new_uninit();

    for i in 0..N::USIZE {
        new_arr[i].write(val);
    }

    unsafe { new_arr.assume_init() }
}
