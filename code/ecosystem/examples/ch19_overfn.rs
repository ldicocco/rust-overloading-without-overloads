// harness: run
//! `#[overload]` (overfn 0.1.2): functions renamed by arity, and a generated
//! macro that counts the arguments.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_overfn`

use overfn::{macros, overload};

// ANCHOR: overfn
#[overload]
fn area(side: f64) -> f64 {
    side * side
}

#[overload]
fn area(w: f64, h: f64) -> f64 {
    w * h
}

macros!(); // writes `macro_rules! area`
// ANCHOR_END: overfn

fn main() {
    // ANCHOR: calls
    println!("{} {}", area!(3.0), area!(2.0, 5.0));
    // What the attribute left behind: two ordinary functions.
    println!("{} {}", area_1(3.0), area_2(2.0, 5.0));
    // ANCHOR_END: calls
}
