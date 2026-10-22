// harness: run
//! A declarative macro writes one impl from a list of type names; we invoke it
//! once per arity.
//!
//! Run with: `cargo run --example ch13_repetition`

use std::fmt::Debug;

trait Describe {
    fn describe(&self) -> Vec<String>;
}

// ANCHOR: macro
macro_rules! impl_describe {
    ($($T:ident),*) => {
        // The type names double as variable names in the pattern below, which
        // is not the usual style for variables: silence the lint.
        #[allow(non_snake_case)]
        impl<$($T: Debug),*> Describe for ($($T,)*) {
            fn describe(&self) -> Vec<String> {
                let ($($T,)*) = self;
                vec![$(format!("{:?}", $T)),*]
            }
        }
    };
}
// ANCHOR_END: macro

// ANCHOR: invocations
impl_describe!();
impl_describe!(A);
impl_describe!(A, B);
impl_describe!(A, B, C);
impl_describe!(A, B, C, D);
impl_describe!(A, B, C, D, E);
impl_describe!(A, B, C, D, E, F);
// ANCHOR_END: invocations

fn main() {
    println!("{:?}", ().describe());
    println!("{:?}", ("two", 2.0).describe());
    println!("{:?}", (1, 2, 3, 4, 5, 6).describe());
}
