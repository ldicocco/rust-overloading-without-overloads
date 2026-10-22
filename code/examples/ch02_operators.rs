// harness: run
//! Operators are traits with a type parameter for the right-hand side, so `*`
//! can mean three different things for one type.
//!
//! Run with: `cargo run --example ch02_operators`

use std::ops::Mul;

// ANCHOR: v2
#[derive(Debug, Clone, Copy, PartialEq)]
struct V2(f64, f64);

/// vector * number: scale.
impl Mul<f64> for V2 {
    type Output = V2;
    fn mul(self, k: f64) -> V2 {
        V2(self.0 * k, self.1 * k)
    }
}

/// number * vector: scale, the other way round.
impl Mul<V2> for f64 {
    type Output = V2;
    fn mul(self, v: V2) -> V2 {
        v * self
    }
}

/// vector * vector: the dot product, a number.
impl Mul<V2> for V2 {
    type Output = f64;
    fn mul(self, other: V2) -> f64 {
        self.0 * other.0 + self.1 * other.1
    }
}
// ANCHOR_END: v2

fn main() {
    // ANCHOR: calls
    let v = V2(1.0, 2.0);
    println!("{:?}", v * 3.0);
    println!("{:?}", 3.0 * v);
    println!("{:?}", v * V2(4.0, 5.0));
    // ANCHOR_END: calls

    // ANCHOR: std
    let s = String::from("over") + "load"; // String + &str
    let n = 7 * 6; // i32 * i32
    let d = std::time::Duration::from_millis(1500) * 2; // Duration * u32
    println!("{s} {n} {d:?}");
    // ANCHOR_END: std
}
