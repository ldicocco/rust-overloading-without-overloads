// harness: run
//! A function item is a value, and its type belongs to it alone: two functions
//! with the same signature still have two different types.
//!
//! Run with: `cargo run --example ch01_fn_items_are_values`

use std::any::type_name;
use std::mem::size_of_val;

/// The name of the type of a value (for printing only: the exact text of
/// `type_name` is not guaranteed by Rust).
fn type_of<T>(_: &T) -> &'static str {
    type_name::<T>()
}

fn double(x: i32) -> i32 {
    x * 2
}

fn square(x: i32) -> i32 {
    x * x
}

fn main() {
    // ANCHOR: items
    let f = double;
    let g = square;
    println!("f has type {} ({} bytes)", type_of(&f), size_of_val(&f));
    println!("g has type {} ({} bytes)", type_of(&g), size_of_val(&g));
    // ANCHOR_END: items

    // ANCHOR: pointer
    let p: fn(i32) -> i32 = double;
    println!("p has type {} ({} bytes)", type_of(&p), size_of_val(&p));

    let table: [fn(i32) -> i32; 2] = [double, square];
    let results: Vec<i32> = table.iter().map(|h| h(7)).collect();
    println!("double(7), square(7) = {results:?}");
    // ANCHOR_END: pointer

    // ANCHOR: closure
    let add_one = |x: i32| x + 1;
    println!(
        "add_one has type {} ({} bytes)",
        type_of(&add_one),
        size_of_val(&add_one)
    );
    // ANCHOR_END: closure
}
