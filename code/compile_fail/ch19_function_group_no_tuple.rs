// harness: compile-fail E0061 workspace=ecosystem extern=function_group
//! The group is an ordinary function of one argument, the tuple.
use function_group::function_group;

function_group! {
    fn area -> f64 {
        (side: f64) { side * side }
        (w: f64, h: f64) { w * h }
    }
}

// ANCHOR: call
pub fn caller() -> f64 {
    area(2.0, 5.0)
}
// ANCHOR_END: call
