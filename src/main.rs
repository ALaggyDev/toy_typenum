use std::{
    any::type_name,
    mem::MaybeUninit,
    ops::{Deref, DerefMut},
    vec,
};

use toy_typenum::{
    array::{GenericArray, from_elem},
    *,
};

fn main() {
    println!("Hello, world!");

    do_test();
}

fn do_test() {
    println!("{}", consts::U61::USIZE);
    println!("{}", <Add<consts::U91, consts::U121>>::USIZE);

    println!("{}", <Sub<consts::U91, consts::U90>>::USIZE);

    println!("{}", size_of::<GenericArray<u8, consts::U41>>());

    println!("{}", size_of::<[Element; 40]>());
    println!("{}", size_of::<GenericArray<Element, consts::U40>>());

    let mut array: GenericArray<u32, consts::U5> = GenericArray::from_array([1, 2, 3, 4, 5]);
    println!("{:?}", &*array);
    array.as_slice();

    array[2] = 999;
    println!("{:?}", &*array);
    [2].each_ref();

    // let old = vec![Element{a: 2, b: 3}];
    // old.clone()
    // let old = [2, 3];
    // old.clone();

    // unsafe {
    //     let idk = Box::<[u32]>::new_uninit_slice(5);
    //     idk.assume_init();

    // }

    // let mut new_array: GenericArray<MaybeUninit<u32>, consts::U5> = GenericArray::new_uninit();

    let cloned_array = array.clone();
    println!("{:?}", &*cloned_array);

    let lol = [2, 3, 2];
    hahahaa(lol);
    hahahaa(lol);

    [2, 2].into_iter();

    let mut array_2 = from_elem::<_, consts::U10>(5);

    type_op_test::real_test();
    // ski::real_test();
}

fn hahahaa(lol: [u32; 3]) {}

#[derive(Clone, Debug)]
struct Element {
    a: u32,
    b: u8,
}
