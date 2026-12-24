// harness: compile-fail E0277 extern=tupled
//! No clause takes these arguments.
use tupled::{call, overload};

// ANCHOR: call
overload! {
    pub fn area {
        (side: f64) -> f64 { side * side }
        (w: f64, h: f64) -> f64 { w * h }
    }
}

pub fn caller() {
    call!(area("a circle"));
}
// ANCHOR_END: call
