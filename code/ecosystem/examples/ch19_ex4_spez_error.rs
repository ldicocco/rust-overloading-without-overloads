// harness: run
//! Chapter 19, Exercise 4: a fourth tier, for errors, in front of the others.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_ex4_spez_error`

use spez::spez;
use std::error::Error;
use std::fmt::{Debug, Display};

// ANCHOR: solution
macro_rules! describe {
    ($value:expr) => {
        spez! {
            for v = &$value;
            match<T: Error> &T -> String { format!("Error: {v}") }
            match<T: Display> &T -> String { format!("Display: {v}") }
            match<T: Debug> &T -> String { format!("Debug: {v:?}") }
            match<T> T -> String { format!("a {}", std::any::type_name::<T>()) }
        }
    };
}
// ANCHOR_END: solution

fn main() {
    println!("{}", describe!("x".parse::<i32>().unwrap_err()));
    println!("{}", describe!(7));
    println!("{}", describe!(Some(7)));
}
