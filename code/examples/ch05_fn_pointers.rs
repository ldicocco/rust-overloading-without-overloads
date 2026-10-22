// harness: run
//! Function pointers: one type for all functions with the same signature.
//! Function items and closures that capture nothing coerce to them.
//!
//! Run with: `cargo run --example ch05_fn_pointers`

use std::mem::size_of;

fn double(x: i32) -> i32 {
    x * 2
}

fn triple(x: i32) -> i32 {
    x * 3
}

fn identity<T>(x: T) -> T {
    x
}

fn main() {
    // ANCHOR: array
    // Three different types, one function-pointer type: the array needs one.
    let ops: [fn(i32) -> i32; 4] = [double, triple, |x| x + 1, identity::<i32>];
    let results: Vec<i32> = ops.iter().map(|op| op(10)).collect();
    println!("{results:?}");
    // ANCHOR_END: array

    // ANCHOR: variable
    // With the pointer type written down, one variable can hold either function.
    let mut op: fn(i32) -> i32 = double;
    println!("double: {}", op(7));
    op = triple;
    println!("triple: {}", op(7));
    // ANCHOR_END: variable

    // ANCHOR: size
    println!(
        "size of fn(i32) -> i32: {} bytes",
        size_of::<fn(i32) -> i32>()
    );
    // ANCHOR_END: size
}
