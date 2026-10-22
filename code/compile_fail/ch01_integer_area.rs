// harness: compile-fail E0277
//! An integer literal is not an `f64`, and Rust does not convert it.

pub trait Shape {
    fn area(self) -> f64;
}

impl Shape for f64 {
    fn area(self) -> f64 {
        self * self
    }
}

impl Shape for (f64, f64) {
    fn area(self) -> f64 {
        self.0 * self.1
    }
}

pub fn area(shape: impl Shape) -> f64 {
    shape.area()
}

// ANCHOR: caller
pub fn caller() -> f64 {
    area(3)
}
// ANCHOR_END: caller
