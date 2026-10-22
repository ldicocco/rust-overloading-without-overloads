// harness: compile-fail E0117
//! A foreign trait for a foreign type: neither belongs to this crate.
use std::fmt::{self, Display};

// ANCHOR: impl
impl Display for (u8, u8) {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.0, self.1)
    }
}
// ANCHOR_END: impl
