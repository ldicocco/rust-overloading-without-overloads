// harness: compile-fail E0277 extern=overload_lab
//! Exercise 3: an overload set is not a function.

use overload_lab::overload;

overload! {
    pub fn describe {
        (s: &str) -> String { format!("str {s:?}") }
    }
}

// ANCHOR: caller
pub fn caller() -> [String; 2] {
    ["a", "b"].map(describe)
}
// ANCHOR_END: caller
