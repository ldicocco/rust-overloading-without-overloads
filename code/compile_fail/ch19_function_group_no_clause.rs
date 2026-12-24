// harness: compile-fail E0277 workspace=ecosystem extern=function_group
//! No clause of the group takes a string.
use function_group::function_group;

function_group! {
    fn area -> f64 {
        (side: f64) { side * side }
        (w: f64, h: f64) { w * h }
    }
}

// ANCHOR: call
pub fn caller() -> f64 {
    area(("a circle",))
}
// ANCHOR_END: call
