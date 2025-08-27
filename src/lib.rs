use std::marker::PhantomData;

mod add;
mod sub;
mod reduce;
pub mod type_op_test;
pub mod array;
pub mod consts;

pub use add::*;
pub use sub::*;
pub use reduce::*;

pub struct B0;
pub struct B1;

pub trait Bit {
    const USIZE: usize;
}

impl Bit for B0 {
    const USIZE: usize = 0;
}
impl Bit for B1 {
    const USIZE: usize = 1;
}

pub struct UTerm;

pub struct UInt<U: Unsigned, B: Bit> {
    _u: PhantomData<U>,
    _b: PhantomData<B>,
}

pub trait Unsigned {
    const USIZE: usize;
}

impl Unsigned for UTerm {
    const USIZE: usize = 0;
}

impl<U: Unsigned, B: Bit> Unsigned for UInt<U, B> {
    const USIZE: usize = (U::USIZE << 1) + B::USIZE;
}
