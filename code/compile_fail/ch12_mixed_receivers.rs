// harness: compile-fail "must have the same receiver" extern=overload_lab
//! One clause borrows `self`, the other consumes it: they cannot share a trait
//! method, so the macro refuses.

use overload_lab::overloads;

pub struct Counter(u32);

// ANCHOR: impl_block
#[overloads]
impl Counter {
    pub fn total(&self) -> u32 {
        self.0
    }

    pub fn total(self, extra: u32) -> u32 {
        self.0 + extra
    }
}
// ANCHOR_END: impl_block
