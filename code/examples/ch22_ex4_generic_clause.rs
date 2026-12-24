// harness: run
//! Exercise 4: a clause that `overload!` cannot write.
//!
//! Run with: `cargo run --example ch22_ex4_generic_clause`

use tupled::{Overload, call, overload};

// ANCHOR: solution
overload! {
    fn count {
        (text: &str) -> usize { text.chars().count() }
        (from: u32, to: u32) -> usize { (from..to).count() }
    }
}

/// The clause for slices, of any length and any element.
impl<T> Overload<(&[T],)> for count {
    type Output = usize;
    fn call(&self, (items,): (&[T],)) -> usize {
        items.len()
    }
}

fn main() {
    println!("{}", call!(count("naïve")));
    println!("{}", call!(count(3, 7)));
    println!("{}", call!(count(["a", "b"].as_slice())));
}
// ANCHOR_END: solution
