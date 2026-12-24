// harness: compile-fail "unexpected `cfg` condition name" extern=tupled
//! A condition is checked even if the method gets its `#[must_use]` from another clause.
#![deny(unexpected_cfgs)]
use tupled::overloads;

pub struct Lamp;

// ANCHOR: clauses
#[overloads]
impl Lamp {
    #[must_use]
    pub fn level(&self) -> u8 {
        10
    }
    #[cfg_attr(unix_like, must_use)]
    pub fn level(&self, max: u8) -> u8 {
        max.min(10)
    }
}
// ANCHOR_END: clauses
