// harness: run
//! The three tiers of Chapter 4 (`Display`, `Debug`, a placeholder), with the
//! `spez!` macro (spez 0.1.2) writing the autoref machinery.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_spez_describe`

use spez::spez;
use std::fmt::{Debug, Display};

// ANCHOR: describe
macro_rules! describe {
    ($value:expr) => {
        spez! {
            for v = &$value;
            match<T: Display> &T -> String { format!("Display: {v}") }
            match<T: Debug> &T -> String { format!("Debug: {v:?}") }
            match<T> T -> String { format!("a {}", std::any::type_name::<T>()) }
        }
    };
}
// ANCHOR_END: describe

struct Opaque;

fn main() {
    // ANCHOR: calls
    println!("{}", describe!(7));
    println!("{}", describe!(vec![1, 2]));
    println!("{}", describe!(Opaque));
    // ANCHOR_END: calls

    // ANCHOR: generic
    fn in_a_generic_function<T: Debug>(value: T) -> String {
        describe!(value)
    }
    println!("{}", in_a_generic_function(7));
    // ANCHOR_END: generic
}
