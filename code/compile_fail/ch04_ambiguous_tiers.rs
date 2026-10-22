// harness: compile-fail E0034
//! Two tiers at the same reference level: when both apply, method lookup finds
//! two candidates in the same step, and that is an error, not a choice.
use std::fmt::{Debug, Display};

pub struct W<T>(pub T);

pub trait ViaDisplay {
    fn describe(&self) -> String;
}
impl<T: Display> ViaDisplay for &W<T> {
    fn describe(&self) -> String {
        format!("{}", self.0)
    }
}

// ANCHOR: mistake
pub trait ViaDebug {
    fn describe(&self) -> String;
}
// Meant to be `&&W<T>`, one level lower.
impl<T: Debug> ViaDebug for &W<T> {
    fn describe(&self) -> String {
        format!("{:?}", self.0)
    }
}

pub fn caller() -> String {
    (&&W(42)).describe()
}
// ANCHOR_END: mistake
