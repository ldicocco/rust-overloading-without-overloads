// harness: compile-fail E0277 extern=overload_lab
//! Exercise 1: two unsigned clauses and an unsuffixed literal.

use overload_lab::{ov, overload};

// ANCHOR: solution
overload! {
    pub fn pick {
        (n: u8) -> &'static str { "u8" }
        (n: u16) -> &'static str { "u16" }
    }
}

pub fn caller() -> &'static str {
    ov!(pick(300))
}
// ANCHOR_END: solution
