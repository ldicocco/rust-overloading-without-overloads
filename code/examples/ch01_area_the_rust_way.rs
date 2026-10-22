// harness: run
//! The Java pair `area(int)` / `area(int, int)`, the Rust way: one function,
//! one trait, one impl per kind of argument.
//!
//! Run with: `cargo run --example ch01_area_the_rust_way`

// ANCHOR: trait
/// Everything `area` accepts.
trait Shape {
    fn area(self) -> f64;
}

/// A square, given by its side.
impl Shape for f64 {
    fn area(self) -> f64 {
        self * self
    }
}

/// A rectangle, given by its width and height.
impl Shape for (f64, f64) {
    fn area(self) -> f64 {
        self.0 * self.1
    }
}
// ANCHOR_END: trait

// ANCHOR: function
fn area(shape: impl Shape) -> f64 {
    shape.area()
}
// ANCHOR_END: function

// ANCHOR: open
/// A type from "another crate": it joins the set with one more impl.
struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn area(self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}
// ANCHOR_END: open

fn main() {
    // ANCHOR: calls
    println!("{}", area(3.0));
    println!("{}", area((3.0, 4.0)));
    println!("{:.4}", area(Circle { radius: 1.0 }));
    // ANCHOR_END: calls
}
