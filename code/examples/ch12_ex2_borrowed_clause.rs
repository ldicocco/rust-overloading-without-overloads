// harness: run
//! Exercise 2: a clause that borrows its argument.
//!
//! Run with: `cargo run --example ch12_ex2_borrowed_clause`

use overload_lab::{ov, overload};

#[derive(Debug)]
struct Circle {
    r: f64,
}

// ANCHOR: solution
overload! {
    pub fn area {
        (c: Circle) -> f64 { std::f64::consts::PI * c.r * c.r }
        (c: &Circle) -> f64 { std::f64::consts::PI * c.r * c.r }
    }
}

fn main() {
    let c = Circle { r: 2.0 };
    let borrowed = ov!(area(&c));
    println!("{borrowed:.3} {c:?}"); // `c` is still ours
    let moved = ov!(area(c));
    println!("{moved:.3}");
}
// ANCHOR_END: solution
