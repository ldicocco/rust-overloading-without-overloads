// harness: compile-fail E0277 extern=overload_lab
//! Two integer clauses, neither of them `i32`: the literal falls back to `i32`.

use overload_lab::{ov, overload};

// ANCHOR: set
overload! {
    pub fn small {
        (n: u8) -> String { format!("u8 {n}") }
        (n: i64) -> String { format!("i64 {n}") }
    }
}

pub fn caller() -> String {
    ov!(small(7))
}
// ANCHOR_END: set
