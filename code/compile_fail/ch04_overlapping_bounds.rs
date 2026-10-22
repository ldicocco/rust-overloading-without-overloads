// harness: compile-fail E0119
//! "Use Display if there is one, else Debug" cannot be written as two blanket
//! impls: a type may implement both traits, so the impls overlap.
use std::fmt::{Debug, Display};

pub trait Describe {
    fn describe(&self) -> String;
}

// ANCHOR: impls
impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("{self}")
    }
}

impl<T: Debug> Describe for T {
    fn describe(&self) -> String {
        format!("{self:?}")
    }
}
// ANCHOR_END: impls
