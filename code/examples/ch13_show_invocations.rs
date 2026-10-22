// harness: run
//! What the procedural macros pass to their callback, made visible with a
//! callback that prints its input.
//!
//! Run with: `cargo run --example ch13_show_invocations`

use overload_lab::{all_tuples, all_tuples_split};

// ANCHOR: show
/// Print the tokens this macro receives, as a string.
macro_rules! show {
    ($($input:tt)*) => {
        println!("callback!({});", stringify!($($input)*));
    };
}

fn main() {
    all_tuples!(show, 0, 3, T);
    println!();
    all_tuples_split!(show, 1, 3, T);
}
// ANCHOR_END: show
