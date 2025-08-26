use crate::*;

pub trait TSub<Rhs: Unsigned>: Unsigned {
    type Output: Unsigned;
}

pub type Sub<Ul, Ur> = <Ul as TSub<Ur>>::Output;

impl TSub<UTerm> for UTerm {
    type Output = UTerm;
}

impl<U: Unsigned, B: Bit> TSub<UTerm> for UInt<U, B> {
    type Output = UInt<U, B>;
}

impl<Ul: Unsigned, Ur: Unsigned> TSub<UInt<Ur, B0>> for UInt<Ul, B0>
where
    Ul: TSub<Ur>,
    Sub<Ul, Ur>: TCombine<B0>
{
    type Output = Combine<Sub<Ul, Ur>, B0>;
}

impl<Ul: Unsigned, Ur: Unsigned> TSub<UInt<Ur, B0>> for UInt<Ul, B1>
where
    Ul: TSub<Ur>,
{
    type Output = UInt<Sub<Ul, Ur>, B1>;
}

impl<Ul: Unsigned, Ur: Unsigned> TSub<UInt<Ur, B1>> for UInt<Ul, B0>
where
    Ul: TSub<Ur>,
    Sub<Ul, Ur>: TSub<consts::U1>,
{
    type Output = UInt<Sub<Sub<Ul, Ur>, consts::U1>, B1>;
}

impl<Ul: Unsigned, Ur: Unsigned> TSub<UInt<Ur, B1>> for UInt<Ul, B1>
where
    Ul: TSub<Ur>,
    Sub<Ul, Ur>: TCombine<B0>
{
    type Output = Combine<Sub<Ul, Ur>, B0>;
}
