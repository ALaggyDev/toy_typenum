use std::{any::type_name, marker::PhantomData};

use type_operators::*;

type_operators! {
    [A, B, C, D, E]

    concrete UInt => usize {
        UTerm => 0,
        B0(U: UInt) => U * 2,
        B1(U: UInt) => U * 2 + 1,
    }

    (Add) TAdd(UInt, UInt): UInt {
        [UTerm, UTerm] => UTerm
        forall (U: UInt) {
            [UTerm, (B0 U)] => (B0 U)
            [UTerm, (B1 U)] => (B1 U)
            [(B0 U), UTerm] => (B0 U)
            [(B1 U), UTerm] => (B1 U)
        }
        forall (Ul: UInt, Ur: UInt) {
            [(B0 Ul), (B0 Ur)] => (B0 (# Ul Ur))
            [(B0 Ul), (B1 Ur)] => (B1 (# Ul Ur))
            [(B1 Ul), (B0 Ur)] => (B1 (# Ul Ur))
            [(B1 Ul), (B1 Ur)] => (B0 (# (# Ul Ur) U1))
        }
    }

    (Mul) TMul(UInt, UInt): UInt {
        forall (Ul: UInt) {
            [Ul, UTerm] => UTerm
        }
        forall (Ul: UInt, Ur: UInt) {
            [Ul, (B0 Ur)] => (B0 (# Ul Ur))
            [Ul, (B1 Ur)] => (@TAdd (B0 (# Ul Ur)) Ul)
        }
    }

    (Eq) TEq(UInt, UInt): Bool {
        [UTerm, UTerm] => True
        forall (U: UInt) {
            [UTerm, (B0 U)] => False
            [UTerm, (B1 U)] => False
            [(B0 U), UTerm] => False
            [(B1 U), UTerm] => False
        }
        forall (Ul: UInt, Ur: UInt) {
            [(B0 Ul), (B0 Ur)] => (# Ul Ur)
            [(B0 Ul), (B1 Ur)] => False
            [(B1 Ul), (B0 Ur)] => False
            [(B1 Ul), (B1 Ur)] => (# Ul Ur)
        }
    }
}

type_operators! {
    [A, B, C, D, E]

    concrete Bool => bool {
        False => false,
        True => true,
    }

    (Not) TNot(Bool): Bool {
        [False] => False
        [True] => True
    }

    (And) TAnd(Bool, Bool): Bool {
        [False, False] => False
        [False, True] => False
        [True, False] => False
        [True, True] => True
    }

    (Or) TOr(Bool, Bool): Bool {
        [False, False] => False
        [False, True] => True
        [True, False] => True
        [True, True] => True
    }

    (Xor) TXor(Bool, Bool): Bool {
        [False, False] => False
        [False, True] => True
        [True, False] => True
        [True, True] => False
    }

    (If) TIf(Bool, All, All): All {
        forall (L: All, R: All) {
            [False, L, R] => R
            [True, L, R] => L
        }
    }
}

type_operators! {
    [A, B, C, D, E]

    // A array, defined recursively with log_2(n) depth
    data Array {
        ATerm,
        AItem(All),
        ANode(Array, Array), // left array & right array
    }

    (CreateArray) TCreateArray(UInt): Array {
        [(B1 UTerm)] => ATerm
        forall (U: UInt) {
            [(B0 U)] => (ANode (# U) (# U))
            [(B1 U)] => (ANode (# (@TAdd U U1)) (# U))
        }
    }

    (CreateArrayWithDefault) TCreateArrayWithDefault(UInt, All): Array {
        forall (V: All) {
            [(B1 UTerm), V] => (AItem V)
            forall (U: UInt) {
                [(B0 U), V] => (ANode (# U V) (# U V))
                // [(B1 U), V] => (ANode (# (@TAdd U U1) V) (# U V))
                [(B1 (B0 U)), V] => (ANode (# (B1 U) V) (# (B0 U) V))
                [(B1 (B1 U)), V] => (ANode (# (@TAdd (B1 U) U1) V) (# (B1 U) V))
            }
        }
    }

    (Select) TSelect(Array, UInt): All {
        forall (Val: All) {
            [(AItem Val), UTerm] => Val
        }
        forall (Al: Array, Ar: Array, U: UInt) {
            [(ANode Al Ar), (B0 U)] => (# Al U)
            [(ANode Al Ar), (B1 U)] => (# Ar U)
        }
        forall (Al: Array, Ar: Array) {
            [(ANode Al Ar), UTerm] => (# Al UTerm)
        }
    }

    (SetValue) TSetValue(Array, UInt, All): Array {
        forall (NewVal: All) {
            [ATerm, UTerm, NewVal] => (AItem NewVal)
            forall (Val: All) {
                [(AItem Val), UTerm, NewVal] => (AItem NewVal)
            }

            forall (Al: Array, Ar: Array, U: UInt) {
                [(ANode Al Ar), (B0 U), NewVal] => (ANode (# Al U NewVal) Ar)
                [(ANode Al Ar), (B1 U), NewVal] => (ANode Al (# Ar U NewVal))
            }
            forall (Al: Array, Ar: Array) {
                [(ANode Al Ar), UTerm, NewVal] => (ANode (# Al UTerm NewVal) Ar)
            }
        }
    }
}

type_operators! {
    [A, B, C, D, E]

    (LoopSubject) TLoopSubject(Array): Array {
        forall (A: Array) {
            [A] => (& (@TSetValue (@TSetValue A (@TAdd (@TSelect A U0) U1) (@TSelect A U0)) U0 (@TAdd (@TSelect A U0) U1)) where (Select<A, UTerm>: UInt))
        }
    }

    // arr, len
    (Looper) TLooper(Array, UInt): Array {
        forall (A: Array) {
            [A, UTerm] => A
            forall (U: UInt) {
                [A, (B0 U)] => (# (# A U) U)
                [A, (B1 U)] => (@TLoopSubject (# (# A U) U))
            }
        }
    }
}

// Unsigned int
pub type U0 = UTerm;
pub type U1 = B1<UTerm>;
pub type U2 = B0<B1<UTerm>>;
pub type U3 = B1<B1<UTerm>>;
pub type U4 = B0<B0<B1<UTerm>>>;
pub type U5 = B1<B0<B1<UTerm>>>;
pub type U6 = B0<B1<B1<UTerm>>>;
pub type U7 = B1<B1<B1<UTerm>>>;

macro_rules! t_arr {
    () => {
        ATerm
    };
    ($first:ty) => {
        AItem<$first>
    };
    ($first:ty, $($right:ty, $left:ty),* $(,)?) => {
        ANode<t_arr![$first, $($left),*], t_arr![$($right),*]>
    };
    ($($left:ty, $right:ty),* $(,)?) => {
        ANode<t_arr![$($left),*], t_arr![$($right),*]>
    };
}

pub fn real_test() {
    println!("{}", <Add<U4, U7> as UInt>::reify());
    println!("{}", <Mul<U4, U7> as UInt>::reify());

    test_array();
    test_bool();
    test_loop();
}

fn test_array() {
    type Arr = t_arr![u8, u16, u32, u64, u128];
    println!("{:?}", type_name::<Arr>());

    type B = Select<Arr, U1>;
    println!("{:?}", type_name::<B>());

    type NewArr = SetValue<Arr, U2, char>;
    println!("{:?}", type_name::<NewArr>());

    type C = Select<NewArr, U2>;
    println!("{:?}", type_name::<C>());
}

fn test_bool() {
    type Res = Xor<And<True, Not<False>>, True>;
    println!("{:?}", type_name::<Res>());

    type Ans = If<Res, U4, U1>;
    println!("{:?}", type_name::<Ans>());
}

fn test_loop() {
    println!("NEW TEST");

    type OldArr = SetValue<CreateArrayWithDefault<U6, u8>, U1, char>;
    println!("{:?}", type_name::<Select<OldArr, U0>>());

    type Arr = t_arr![U0, u16, u32, u64, u128];

    type NewArr = Looper<Arr, U4>;
    // println!("{:?}", type_name::<NewArr>());

    println!("{:?}", type_name::<Select<NewArr, U0>>());
    println!("{:?}", type_name::<Select<NewArr, U1>>());
    println!("{:?}", type_name::<Select<NewArr, U2>>());
    println!("{:?}", type_name::<Select<NewArr, U3>>());
    println!("{:?}", type_name::<Select<NewArr, U4>>());
}
