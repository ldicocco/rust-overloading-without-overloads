// harness: run
//! Exercise 1: a closure is laid out like a struct of its captures.
//!
//! Run with: `cargo run --example ch05_ex1_closure_sizes`

use std::mem::size_of_val;

fn main() {
    // ANCHOR: solution
    let small: u8 = 1;
    let big: u64 = 2;
    // Moves a u8 and a u64 in: like `struct { small: u8, big: u64 }`.
    let by_value = move || u64::from(small) + big;
    // Borrows both: like `struct { small: &u8, big: &u64 }`.
    let by_reference = || u64::from(small) + big;
    // Uses `big` only: only `big` is captured.
    let one_capture = move || big * 2;

    println!("by value:     {} bytes", size_of_val(&by_value));
    println!("by reference: {} bytes", size_of_val(&by_reference));
    println!("one capture:  {} bytes", size_of_val(&one_capture));
    // ANCHOR_END: solution
    assert_eq!(by_value() + by_reference() + one_capture(), 10);
}
