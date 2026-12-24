// harness: compile-fail E0463 target=thumbv6m-none-eabi
//! A library without `#![no_std]`, for a target that has no `std`.

// ANCHOR: code
pub fn sum(a: u32, b: u32) -> u32 {
    a + b
}
// ANCHOR_END: code
