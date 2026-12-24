// harness: compile-fail E0433
//! In a `no_std` crate, the name `std` does not exist.
#![no_std]

// ANCHOR: code
pub fn largest(a: u32, b: u32) -> u32 {
    std::cmp::max(a, b)
}
// ANCHOR_END: code
