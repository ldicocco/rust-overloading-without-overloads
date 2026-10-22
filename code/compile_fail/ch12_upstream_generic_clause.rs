// harness: compile-fail E0119 extern=overload_lab
//! `u8` does not implement `AsRef<str>` today, but the standard library could
//! add that impl, and coherence must allow for it.

use overload_lab::overloads;

pub struct Label(String);

// ANCHOR: impl_block
#[overloads]
impl Label {
    pub fn set(&mut self, n: u8) {
        self.0 = n.to_string();
    }

    pub fn set<S: AsRef<str>>(&mut self, s: S) {
        self.0 = s.as_ref().to_string();
    }
}
// ANCHOR_END: impl_block
