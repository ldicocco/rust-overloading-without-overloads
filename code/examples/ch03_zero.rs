// harness: run
//! A trait of our own whose method is overloaded only on its result type.
//!
//! Run with: `cargo run --example ch03_zero`

use std::ops::Add;

// ANCHOR: zero
/// A value to start a sum from.
trait Zero {
    fn zero() -> Self;
}

impl Zero for i32 {
    fn zero() -> i32 {
        0
    }
}

impl Zero for f64 {
    fn zero() -> f64 {
        0.0
    }
}

impl Zero for String {
    fn zero() -> String {
        String::new()
    }
}

/// A pair of zeros is a zero: the impl for a tuple uses the impls for its parts.
impl<A: Zero, B: Zero> Zero for (A, B) {
    fn zero() -> (A, B) {
        (A::zero(), B::zero())
    }
}
// ANCHOR_END: zero

// ANCHOR: total
fn total<T: Zero + Add<Output = T> + Clone>(items: &[T]) -> T {
    items.iter().cloned().fold(T::zero(), |acc, x| acc + x)
}
// ANCHOR_END: total

fn main() {
    // ANCHOR: calls
    let pair: (i32, String) = Zero::zero();
    println!("{pair:?}");
    println!("{}", total(&[1, 2, 3]));
    println!("{}", total(&[0.5, 0.25]));
    println!("{}", total::<i32>(&[]));
    // ANCHOR_END: calls
}
