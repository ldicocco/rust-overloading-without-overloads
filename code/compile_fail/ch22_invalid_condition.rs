// harness: compile-fail E0539 extern=tupled
//! A condition that the compiler does not accept is reported once.
use tupled::overloads;

pub struct Lamp;

// ANCHOR: clauses
#[overloads]
impl Lamp {
    /// Full brightness.
    #[cfg(feature("bright"))]
    pub fn on(&self) {}
    pub fn on(&self, _level: u8) {}
}
// ANCHOR_END: clauses
