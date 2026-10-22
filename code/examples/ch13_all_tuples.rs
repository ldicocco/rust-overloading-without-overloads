// harness: run
//! The procedural macros of `overload-macros` write the invocations for us:
//! `all_tuples!` and `all_tuples_split!`, for every arity up to twelve.
//!
//! Run with: `cargo run --example ch13_all_tuples`

use overload_lab::{all_tuples, all_tuples_split};
use std::fmt::Debug;

trait Describe {
    fn describe(&self) -> Vec<String>;
}

macro_rules! impl_describe {
    ($($T:ident),*) => {
        #[allow(non_snake_case)]
        impl<$($T: Debug),*> Describe for ($($T,)*) {
            fn describe(&self) -> Vec<String> {
                let ($($T,)*) = self;
                vec![$(format!("{:?}", $T)),*]
            }
        }
    };
}

trait SplitLast {
    type Init;
    type Last;
    fn split_last(self) -> (Self::Init, Self::Last);
}

macro_rules! impl_split_last {
    ([$($I:ident),*], $L:ident) => {
        #[allow(non_snake_case)]
        impl<$($I,)* $L> SplitLast for ($($I,)* $L,) {
            type Init = ($($I,)*);
            type Last = $L;
            fn split_last(self) -> (Self::Init, Self::Last) {
                let ($($I,)* $L,) = self;
                (($($I,)*), $L)
            }
        }
    };
}

// ANCHOR: invocations
// impl_describe!(); impl_describe!(T0); ... impl_describe!(T0, .., T11);
all_tuples!(impl_describe, 0, 12, T);

// impl_split_last!([], T1); ... impl_split_last!([T1, .., T11], T12);
all_tuples_split!(impl_split_last, 1, 12, T);
// ANCHOR_END: invocations

fn main() {
    let twelve = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 'L');
    println!("{:?}", twelve.describe());
    let (init, last) = twelve.split_last();
    println!("{} + {last:?}", init.describe().len());
}
