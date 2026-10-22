// harness: run
//! A recursive declarative macro: one invocation, one impl for every prefix of
//! the list of names.
//!
//! Run with: `cargo run --example ch13_every_prefix`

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

// ANCHOR: recursive
/// `impl_every_prefix!([] A B C)` emits `impl_describe!()`,
/// `impl_describe!(A)`, `impl_describe!(A, B)` and `impl_describe!(A, B, C)`.
/// The brackets hold the names already used; each step moves one more in.
macro_rules! impl_every_prefix {
    // Nothing left to move: emit the last impl and stop.
    ([$($done:ident)*]) => {
        impl_describe!($($done),*);
    };
    // Emit the impl for the current prefix, then recurse with one more name.
    ([$($done:ident)*] $next:ident $($rest:ident)*) => {
        impl_describe!($($done),*);
        impl_every_prefix!([$($done)* $next] $($rest)*);
    };
}

impl_every_prefix!([] A B C D E F G H I J K L);
// ANCHOR_END: recursive

fn main() {
    println!("{:?}", ().describe());
    println!("{:?}", (1, 'b', "c").describe());
    let twelve = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
    println!("{} elements", twelve.describe().len());
}
