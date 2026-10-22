// harness: run
//! Exercise 3: a counter that implements `Fn`, thanks to interior mutability.
//!
//! Run with: `cargo run --example ch05_ex3_cell_counter`

use std::cell::Cell;

fn call_twice<F: Fn() -> u32>(f: F) -> u32 {
    f() + f()
}

fn main() {
    // ANCHOR: solution
    let count = Cell::new(0);
    // Only reads `count` (a shared borrow of the Cell): the closure is `Fn`.
    let counter = || {
        count.set(count.get() + 1);
        count.get()
    };
    println!("sum of the two calls: {}", call_twice(counter));
    println!("count afterwards:     {}", count.get());
    // ANCHOR_END: solution
}
