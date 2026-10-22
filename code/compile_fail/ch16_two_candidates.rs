// harness: compile-fail E0283
//! Two impls of `Describe<Format>` for `i32`: nothing tells the compiler which
//! one the call means, so it cannot infer `Format`.

// ANCHOR: code
pub struct Short;
pub struct Long;

pub trait Describe<Format> {
    fn describe(&self) -> String;
}

impl Describe<Short> for i32 {
    fn describe(&self) -> String {
        format!("{self}")
    }
}

impl Describe<Long> for i32 {
    fn describe(&self) -> String {
        format!("the integer {self}")
    }
}

fn print<Format, T: Describe<Format>>(value: T) -> String {
    value.describe()
}

pub fn caller() -> String {
    print(5)
}
// ANCHOR_END: code
