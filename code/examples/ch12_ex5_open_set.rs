// harness: run
//! Exercise 5: an overload set that other crates can extend, through a
//! per-argument trait. The module `other_crate` plays the part of a crate that
//! depends on ours.
//!
//! Run with: `cargo run --example ch12_ex5_open_set`

use overload_lab::{Overload, ov};

// ANCHOR: solution
/// Implement this for your type to make it an argument of `area`.
pub trait HasArea {
    fn area(&self) -> f64;
}

#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
pub struct area;

/// One argument: anything with an area. Other crates implement `HasArea` for
/// their own types, which the orphan rule allows.
impl<T: HasArea> Overload<(T,)> for area {
    type Output = f64;
    fn call(&self, (shape,): (T,)) -> f64 {
        shape.area()
    }
}

/// Two arguments: width and height. A different arity cannot overlap.
impl Overload<(f64, f64)> for area {
    type Output = f64;
    fn call(&self, (w, h): (f64, f64)) -> f64 {
        w * h
    }
}

mod other_crate {
    pub struct Square(pub f64);

    impl super::HasArea for Square {
        fn area(&self) -> f64 {
            self.0 * self.0
        }
    }
}

fn main() {
    println!("{}", ov!(area(other_crate::Square(3.0))));
    println!("{}", ov!(area(2.0, 4.5)));
}
// ANCHOR_END: solution
