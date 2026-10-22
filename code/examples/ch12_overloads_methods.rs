// harness: run
//! `#[overloads]` on an impl block: methods with the same name become clauses
//! of one method that takes a tuple of arguments.
//!
//! Run with: `cargo run --example ch12_overloads_methods`

use overload_lab::{ov, overloads};

#[derive(Debug, Clone, PartialEq)]
struct Shape {
    w: f64,
    h: f64,
}

// ANCHOR: impl_block
#[overloads]
impl Shape {
    /// Scale both sides by the same factor.
    fn scale(&mut self, k: f64) {
        self.w *= k;
        self.h *= k;
    }

    /// Scale each side by its own factor.
    fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }

    /// Scale to fit inside another shape, keeping the proportions.
    fn scale(&mut self, other: &Shape) {
        let k = (other.w / self.w).min(other.h / self.h);
        self.scale((k,));
    }

    /// Not overloaded: left as it is.
    fn area(&self) -> f64 {
        self.w * self.h
    }
}
// ANCHOR_END: impl_block

fn main() {
    // ANCHOR: calls
    let mut s = Shape { w: 1.0, h: 2.0 };
    s.scale((3.0,));
    println!("{s:?}");
    s.scale((2.0, 0.5));
    println!("{s:?}");
    ov!(s.scale(0.5));
    println!("{s:?}");
    let frame = Shape { w: 6.0, h: 6.0 };
    s.scale((&frame,));
    println!("{s:?}, area {}", s.area());
    // ANCHOR_END: calls
}
