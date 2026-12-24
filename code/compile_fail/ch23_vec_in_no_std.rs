// harness: compile-fail E0425 "cannot find macro"
//! The prelude of a `no_std` crate has nothing that allocates.
#![no_std]

// ANCHOR: code
pub fn numbers() -> Vec<u32> {
    vec![1, 2, 3]
}
// ANCHOR_END: code
