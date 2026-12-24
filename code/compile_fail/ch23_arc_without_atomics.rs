// harness: compile-fail E0432 target=thumbv6m-none-eabi
//! `alloc` is there, and `Arc` is not: this processor has no compare-and-swap.
#![no_std]

extern crate alloc;

// ANCHOR: code
use alloc::sync::Arc;

pub fn shared(n: u32) -> Arc<u32> {
    Arc::new(n)
}
// ANCHOR_END: code
