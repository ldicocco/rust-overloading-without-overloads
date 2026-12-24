// harness: compile-fail E0308 extern=tupled
//! The name of a set is a constant, and constants are patterns.
use tupled::{call, overload};

// ANCHOR: shadow
overload! {
    pub fn area {
        (side: f64) -> f64 { side * side }
        (w: f64, h: f64) -> f64 { w * h }
    }
}

pub fn caller() {
    let area = call!(area(3.0));
}
// ANCHOR_END: shadow
