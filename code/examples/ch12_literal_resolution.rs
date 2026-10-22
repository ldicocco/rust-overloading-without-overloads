// harness: run
//! How an unsuffixed literal finds its clause: a single candidate decides the
//! type; with several integer candidates, the literal falls back to `i32`.
//!
//! Run with: `cargo run --example ch12_literal_resolution`

use overload_lab::{ov, overload};

// ANCHOR: sets
overload! {
    /// One integer clause.
    pub fn byte {
        (n: u8) -> String { format!("u8 {n}") }
        (s: &str) -> String { format!("str {s}") }
    }
}

overload! {
    /// Two integer clauses, one of them `i32`.
    pub fn int {
        (n: i32) -> String { format!("i32 {n}") }
        (n: i64) -> String { format!("i64 {n}") }
    }
}

overload! {
    /// Two float clauses.
    pub fn float {
        (x: f32) -> String { format!("f32 {x}") }
        (x: f64) -> String { format!("f64 {x}") }
    }
}
// ANCHOR_END: sets

fn main() {
    // ANCHOR: calls
    println!("{}", ov!(byte(7)));
    println!("{}", ov!(int(7)));
    println!("{}", ov!(int(7i64)));
    println!("{}", ov!(float(0.5)));
    // ANCHOR_END: calls
}
