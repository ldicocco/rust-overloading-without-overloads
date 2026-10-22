// harness: compile-fail E0277 extern=overload_lab
//! A call whose argument tuple matches no clause of the set.

use overload_lab::{ov, overload};

overload! {
    pub fn describe {
        (n: i32) -> String { format!("int {n}") }
        (s: &str) -> String { format!("str {s}") }
    }
}

// ANCHOR: call
pub fn caller() -> String {
    ov!(describe(1.5))
}
// ANCHOR_END: call
