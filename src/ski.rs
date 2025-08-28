use std::any::type_name;

use type_operators::*;

// type_operators! {
//     [A, B, C, D, E]

//     concrete Term => String {
//         S => String::from("S"),
//         K => String::from("K"),
//         I => String::from("I"),
//         App(L: Term, R: Term) => format!("({} {})", L, R),
//     }

//     (Eval) TEval(Term): Term {
//         [S] => S
//         [K] => K
//         [I] => I
//         forall (T1: Term) {
//             [(App S T1)] => (App S (# T1))
//             [(App K T1)] => (App K (# T1))
//             [(App I T1)] => (# T1)
//         }
//         forall (T1: Term, T2: Term) {
//             [(App (App S T1) T2)] => (App (App S (# T1)) (# T2))
//             [(App (App K T1) T2)] => (# T1)
//             [(App (App I T1) T2)] => (# (App (# T1) (# T2)))
//         }
//         forall (T1: Term, T2: Term, T3: Term) {
//             [(App (App (App S T1) T2) T3)] => (# (App (App (# T1) (# T3)) (App (# T2) (# T3)))) // Outside reduce
//             [(App (App (App K T1) T2) T3)] => (# (App (# T1) (# T3)))                   // Outside reduce
//             [(App (App (App I T1) T2) T3)] => (# (App (App (# T1) (# T2)) (# T3)))          // Outside reduce
//         }
//         forall (T1: Term, T2: Term, T3: Term, T4: Term, T5: Term) {
//             [(App (App (App (App T4 T5) T1) T2) T3)] => (# (App (App (App (App (# T4) (# T5)) (# T1)) (# T2)) (# T3))) // Outside reduce
//         }
//     }
// }


// defines SKI terms and Run trait which runs the program
// From https://github.com/colin-r-schultz/rust-ski-types/blob/main/src/main.rs
type_operators! {
    [A, B]

    data Bool {
        T,
        F,
    }

    concrete Term => String {
        S => String::from("S"),
        K => String::from("K"),
        I => String::from("I"),
        App(L: Term, R: Term) => format!("({} {})", L, R),
    }

    (NextState) Step(Term): Term {
        [S] => S
        [K] => K
        [I] => I

        forall (X: Term) {
            [(App S X)] => (App S X)
            [(App K X)] => (App K X)
            [(App I X)] => X
        }

        forall (X: Term, Y: Term) {
            [(App (App S X) Y)] => (App (App S X) Y)
            [(App (App K X) Y)] => X
            [(App (App I X) Y)] => (App X Y)
        }

        forall (X: Term, Y: Term, Z: Term) {
            [(App (App (App S X) Y) Z)] => (App (App X Z) (App Y Z))
            [(App (App (App I X) Y) Z)] => (App (App X Y) Z)
            [(App (App (App K X) Y) Z)] => (App X Z)
        }

        forall (V: Term, W: Term, X: Term, Y: Term, Z: Term) {
            [(App (App (App (App V W) X) Y) Z)] => (App (# (App (App (App V W) X) Y)) Z)
        }
    }

    (CanReduce) Reducible(Term): Bool {
        [S] => F
        [K] => F
        [I] => F

        forall (X: Term) {
            [(App S X)] => F
            [(App K X)] => F
            [(App I X)] => T
        }

        forall (X: Term, Y: Term) {
            [(App (App S X) Y)] => F
            [(App (App K X) Y)] => T
            [(App (App I X) Y)] => T
        }

        forall (W: Term, X: Term, Y: Term, Z: Term) {
            [(App (App (App W X) Y) Z)] => T
        }
    }

    (FinalState) BigStep(Term, Bool): Term {
        forall (X: Term) {
            [X, F] => X
            [X, T] => (# (@Step X) (@Reducible X))
        }
    }

    (Eval) Evaling(Term): Term {
        forall (X: Term) {
            [X] => (@BigStep X (@Reducible X))
        }
    }

}

macro_rules! ski {
    (S) => {
        S
    };
    (K) => {
        K
    };
    (I) => {
        I
    };
    (($($a:tt)+)) => {
        ski![$($a)+]
    };
    ($a:tt $b:tt) => {
        App<ski![$a], ski![$b]>
    };
    ($a:tt $b:tt $($rest:tt)+) => {
        ski![($a $b) $($rest)+]
    };
}

fn pretty_print<C: Term>() -> String {
    let repr = C::reify();
    let mut pretty = String::new();
    let mut depth = 0;
    let mut traversing_left = true;
    for c in repr.chars() {
        if traversing_left && c == '(' {
            depth += 1;
        } else if depth > 0 && c == ')' {
            depth -= 1;
        } else {
            pretty.push(c);
        }
        traversing_left = c == '(';
    }
    pretty
}

pub fn real_test() {
    println!("SKI Test");

    println!("{}", pretty_print::<Eval<ski![S K I (K I S)]>>());
    println!("{}", pretty_print::<Eval<ski![K S (I (S K S I))]>>());
    println!("{}", pretty_print::<Eval<ski![S S S(S I) S]>>());
    println!("{}", pretty_print::<Eval<ski![(S (S (K K) (S (K S) (S (K K) I))) (K (S (S (K S) (S (K K) I)) (K I)))) S K I]>>());
    // println!("{}", pretty_print::<Eval<ski![(S I I) (S I I)]>>());
}
