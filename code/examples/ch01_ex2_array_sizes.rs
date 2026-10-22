// harness: run
//! Exercise 1.2: an array of one function item, and an array of two.
//!
//! Run with: `cargo run --example ch01_ex2_array_sizes`

use std::mem::size_of_val;

fn double(x: i32) -> i32 {
    x * 2
}

fn square(x: i32) -> i32 {
    x * x
}

fn main() {
    // ANCHOR: solution
    let same = [double, double];
    let different = [double, square];
    println!("[double, double]: {} bytes", size_of_val(&same));
    println!("[double, square]: {} bytes", size_of_val(&different));
    // ANCHOR_END: solution
}
