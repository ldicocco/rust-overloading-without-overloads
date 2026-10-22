// harness: compile-fail E0308 extern=overload_lab
//! An overload set is a unit struct, and a `let` cannot shadow a unit struct.

use overload_lab::overload;

overload! {
    pub fn area {
        (w: f64, h: f64) -> f64 { w * h }
    }
}

// ANCHOR: caller
pub fn caller() {
    let area = 2.0 * 3.0;
    println!("{area:?}");
}
// ANCHOR_END: caller
