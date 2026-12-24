// harness: run
//! Chapter 19, Exercise 2: a second set over the same arguments, and generic code
//! that takes any argument of `area` whose result is an `f64`.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_ex2_generic_sum`

use ecosystem_examples::{Area, area};
use invoke::{Invoke, invoke};

// ANCHOR: solution
struct Perimeter;

// The tag is local, so any argument type is allowed, even a bare tuple.
impl Invoke<Perimeter> for (f64, f64) {
    type Output = f64;
    fn invoke(self) -> f64 {
        2.0 * (self.0 + self.1)
    }
}

fn total_area<A: Invoke<Area, Output = f64>>(
    shapes: impl IntoIterator<Item = A>,
) -> f64 {
    shapes.into_iter().map(area).sum()
}
// ANCHOR_END: solution

fn main() {
    println!("{}", invoke(Perimeter, (2.0, 5.0)));
    println!("{}", total_area([(2.0, 5.0), (1.0, 1.0)]));
    println!("{}", total_area([3.0, 4.0]));
}
