// harness: compile-fail E0428
//! Two functions with the same name in one module: Rust does not overload
//! function names, whatever their parameters.

// ANCHOR: area
pub fn area(side: f64) -> f64 {
    side * side
}

pub fn area(width: f64, height: f64) -> f64 {
    width * height
}
// ANCHOR_END: area
