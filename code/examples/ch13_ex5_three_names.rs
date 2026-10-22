// harness: run
//! Exercise 5: what `all_tuples!` passes with three names.
//!
//! Run with: `cargo run --example ch13_ex5_three_names`

use overload_lab::all_tuples;

// ANCHOR: solution
macro_rules! show {
    ($($input:tt)*) => {
        println!("show!({})", stringify!($($input)*));
    };
}

fn main() {
    all_tuples!(show, 1, 2, A, B, C);
}
// ANCHOR_END: solution
