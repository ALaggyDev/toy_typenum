use crate::*;

pub trait TReduce<Rhs: Bit>: Unsigned {
    type Output: Unsigned;
}

pub type Reduce<U, B> = <U as TReduce<B>>::Output;

impl TReduce<B0> for UTerm {
    type Output = UTerm;
}

impl TReduce<B1> for UTerm {
    type Output = UInt<UTerm, B1>;
}

impl<U: Unsigned, Bl: Bit, Br: Bit> TReduce<Br> for UInt<U, Bl> {
    type Output = UInt<UInt<U, Bl>, Br>;
}