// harness: run
//! `overload!` writes the struct and the impls; `ov!` hides the tuple at the
//! call site. Clauses may differ in arity, argument types and return type.
//!
//! Run with: `cargo run --example ch12_overload_macro`

use overload_lab::{ov, overload};

#[derive(Debug)]
struct Circle {
    r: f64,
}

#[derive(Debug)]
struct Rect {
    w: f64,
    h: f64,
}

// ANCHOR: area
overload! {
    /// `area(circle)`, `area(rect)`, `area(w, h)` or `area(radius)`.
    pub fn area {
        (c: Circle) -> f64 { std::f64::consts::PI * c.r * c.r }
        (r: Rect) -> f64 { r.w * r.h }
        (w: f64, h: f64) -> f64 { w * h }
        (radius: f32) -> f64 { std::f64::consts::PI * f64::from(radius).powi(2) }
    }
}
// ANCHOR_END: area

// ANCHOR: describe
overload! {
    /// Clauses can return different types.
    pub fn describe {
        (n: i32) -> String { format!("int {n}") }
        (s: &str) -> String { format!("str {s:?}") }
        () -> &'static str { "nothing" }
        (n: i32, s: &str) -> (i32, usize) { (n, s.len()) }
    }
}
// ANCHOR_END: describe

fn main() {
    // ANCHOR: calls
    println!("{:.3}", ov!(area(Circle { r: 1.0 })));
    println!("{:.3}", ov!(area(Rect { w: 2.0, h: 3.0 })));
    println!("{:.3}", ov!(area(2.0, 5.0)));
    println!("{:.3}", ov!(area(1.0)));

    println!("{}", ov!(describe(7)));
    println!("{}", ov!(describe("seven")));
    println!("{}", ov!(describe()));
    println!("{:?}", ov!(describe(7, "seven")));
    // ANCHOR_END: calls
}
