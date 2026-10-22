// harness: compile-fail E0210
//! A foreign trait for every type `T`: that would include types of other
//! crates, so it is not allowed either.
use std::fmt::{self, Display};

pub trait Named {
    const NAME: &'static str;
}

// ANCHOR: impl
impl<T: Named> Display for T {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", T::NAME)
    }
}
// ANCHOR_END: impl
