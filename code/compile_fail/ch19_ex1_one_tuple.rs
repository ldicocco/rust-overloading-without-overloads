// harness: compile-fail E0277 workspace=ecosystem extern=function_group
//! `(3.0)` is a number in parentheses; the clause is for the tuple `(3.0,)`.
use function_group::function_group;

function_group! {
    fn area -> f64 {
        (side: f64) { side * side }
        (w: f64, h: f64) { w * h }
    }
}

pub fn caller() -> f64 {
    area((3.0))
}
