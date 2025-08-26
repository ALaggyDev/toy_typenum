use crate::*;

pub trait TAdd<Rhs: Unsigned>: Unsigned {
    type Output: Unsigned;
}

pub type Add<Ul, Ur> = <Ul as TAdd<Ur>>::Output;

impl TAdd<UTerm> for UTerm {
    type Output = UTerm;
}

impl<U: Unsigned, B: Bit> TAdd<UTerm> for UInt<U, B> {
    type Output = UInt<U, B>;
}

impl<U: Unsigned, B: Bit> TAdd<UInt<U, B>> for UTerm {
    type Output = UInt<U, B>;
}

impl<Ul: Unsigned, Ur: Unsigned> TAdd<UInt<Ur, B0>> for UInt<Ul, B0>
where
    Ul: TAdd<Ur>,
{
    type Output = UInt<Add<Ul, Ur>, B0>;
}

impl<Ul: Unsigned, Ur: Unsigned> TAdd<UInt<Ur, B0>> for UInt<Ul, B1>
where
    Ul: TAdd<Ur>,
{
    type Output = UInt<Add<Ul, Ur>, B1>;
}

impl<Ul: Unsigned, Ur: Unsigned> TAdd<UInt<Ur, B1>> for UInt<Ul, B0>
where
    Ul: TAdd<Ur>,
{
    type Output = UInt<Add<Ul, Ur>, B1>;
}

impl<Ul: Unsigned, Ur: Unsigned> TAdd<UInt<Ur, B1>> for UInt<Ul, B1>
where
    Ul: TAdd<Ur>,
    Add<Ul, Ur>: TAdd<consts::U1>,
{
    type Output = UInt<Add<Add<Ul, Ur>, consts::U1>, B0>;
}
