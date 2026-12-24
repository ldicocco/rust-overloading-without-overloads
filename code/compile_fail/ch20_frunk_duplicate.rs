// harness: compile-fail E0284 workspace=ecosystem extern=frunk
//! The list has two values of type `u32`, so there are two ways to find one.
use frunk::hlist;

// ANCHOR: pluck
pub fn caller() -> u32 {
    let settings = hlist![8080_u32, "example.org", 500_u32];
    let (port, _): (u32, _) = settings.pluck();
    port
}
// ANCHOR_END: pluck
