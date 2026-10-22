// harness: run
//! Exercise 4: printing thirteen values with `Debug`.
//!
//! Run with: `cargo run --example ch13_ex4_thirteen`

// ANCHOR: solution
fn main() {
    // Nest: a 2-tuple whose first element is a 12-tuple.
    let nested = ((1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12), 13);
    println!("{nested:?}");

    // Or use a type with no arity limit.
    let array = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
    println!("{array:?}");
}
// ANCHOR_END: solution
