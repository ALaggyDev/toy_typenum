use crate::*;

pub trait TCombine<Rhs: Bit>: Unsigned {
    type Output: Unsigned;
}

pub type Combine<U, B> = <U as TCombine<B>>::Output;

impl TCombine<B0> for UTerm {
    type Output = UTerm;
}

impl TCombine<B1> for UTerm {
    type Output = UInt<UTerm, B1>;
}

impl<U: Unsigned, Bl: Bit, Br: Bit> TCombine<Br> for UInt<U, Bl> {
    type Output = UInt<UInt<U, Bl>, Br>;
}