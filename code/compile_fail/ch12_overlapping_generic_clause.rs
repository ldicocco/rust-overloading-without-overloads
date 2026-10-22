// harness: compile-fail E0119 extern=overload_lab
//! A generic clause that covers a concrete one: `f64` is also `Into<f64>`.

use overload_lab::overloads;

pub struct Total(f64);

// ANCHOR: impl_block
#[overloads]
impl Total {
    pub fn add(&mut self, x: f64) {
        self.0 += x;
    }

    pub fn add<T: Into<f64>>(&mut self, x: T) {
        self.0 += x.into();
    }
}
// ANCHOR_END: impl_block
