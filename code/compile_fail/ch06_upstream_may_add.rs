// harness: compile-fail E0119
//! A blanket impl over a foreign trait next to an impl for tuples: the standard
//! library could one day implement `Display` for tuples, so the impls may
//! overlap in the future, and the compiler rejects them now.
use std::fmt::Display;

// ANCHOR: impls
pub trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("{self}")
    }
}

impl<A: Describe, B: Describe> Describe for (A, B) {
    fn describe(&self) -> String {
        format!("({}, {})", self.0.describe(), self.1.describe())
    }
}
// ANCHOR_END: impls
