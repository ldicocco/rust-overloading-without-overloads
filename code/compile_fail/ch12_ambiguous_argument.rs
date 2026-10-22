// harness: compile-fail E0283 extern=overload_lab
//! The argument's type is only known to be "something `u8` converts into", and
//! two clauses fit.

use overload_lab::{ov, overload};

// ANCHOR: set
overload! {
    pub fn widen {
        (n: i32) -> String { format!("i32 {n}") }
        (n: i64) -> String { format!("i64 {n}") }
    }
}

pub fn caller(byte: u8) -> String {
    ov!(widen(byte.into()))
}
// ANCHOR_END: set
