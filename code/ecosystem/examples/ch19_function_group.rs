// harness: run
//! `function_group!` (function_group 0.2.4): one trait per group, implemented for
//! the tuples of argument types, and a real function in front of it.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_function_group`

// The macro copies each body, braces included, into a function body of its own.
#![allow(unused_braces)]

use function_group::function_group;

struct Circle {
    r: f64,
}
struct Rect {
    w: f64,
    h: f64,
}

// ANCHOR: group
function_group! {
    fn area -> f64 {
        (c: Circle) { std::f64::consts::PI * c.r * c.r }
        (r: Rect) { r.w * r.h }
        (w: f64, h: f64) { w * h }
    }
}
// ANCHOR_END: group

fn main() {
    // ANCHOR: calls
    println!("{:.3}", area((Circle { r: 1.0 },)));
    println!("{:.3}", area((Rect { w: 2.0, h: 3.0 },)));
    println!("{:.3}", area((2.0, 5.0)));

    // `area` is a function, so it can be passed to `map` like any other.
    let areas: Vec<f64> = [(1.0, 2.0), (3.0, 4.0)].into_iter().map(area).collect();
    println!("{areas:?}");
    // ANCHOR_END: calls
}
