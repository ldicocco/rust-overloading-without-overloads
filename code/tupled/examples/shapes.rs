//! Overloaded functions with `overload!` and overloaded methods with
//! `#[overloads]`.
//!
//! Run with: `cargo run --example shapes`

use tupled::{call, overload, overloads};

// ANCHOR: set
overload! {
    /// The area of a shape.
    fn area {
        /// A square.
        (side: f64) -> f64 { side * side }
        /// A rectangle.
        (w: f64, h: f64) -> f64 { w * h }
        (shape: &Shape) -> f64 { call!(area(shape.w, shape.h)) }
    }
}
// ANCHOR_END: set

// ANCHOR: methods
struct Shape {
    w: f64,
    h: f64,
}

#[overloads]
impl Shape {
    fn new(side: f64) -> Self {
        Shape { w: side, h: side }
    }
    fn new(w: f64, h: f64) -> Self {
        Shape { w, h }
    }
    fn scale(&mut self, k: f64) {
        self.scale((k, k));
    }
    fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }
}
// ANCHOR_END: methods

struct Drawing {
    shape: Shape,
}

fn main() {
    // ANCHOR: main
    println!("{} {}", call!(area(3.0)), call!(area(2.0, 5.0)));

    let mut drawing = Drawing {
        shape: call!(Shape::new(1.0, 2.0)),
    };
    call!(drawing.shape.scale(3.0));
    call!(drawing.shape.scale(2.0, 0.5));
    println!("{}", call!(area(&drawing.shape)));

    let squares = [1.0, 2.0, 3.0].map(|side| call!(area(side)));
    println!("{squares:?} {}", call!(area(&call!(Shape::new(4.0)))));
    // ANCHOR_END: main
}
