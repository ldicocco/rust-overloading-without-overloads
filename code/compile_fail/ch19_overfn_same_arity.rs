// harness: compile-fail "already exists" workspace=ecosystem extern=overfn
//! overfn tells functions apart by their number of arguments only.
use overfn::overload;

// ANCHOR: same_arity
#[overload]
fn area(side: f64) -> f64 {
    side * side
}

#[overload]
fn area(name: &str) -> String {
    format!("the area of {name}")
}
// ANCHOR_END: same_arity
