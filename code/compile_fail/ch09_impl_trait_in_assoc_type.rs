// harness: compile-fail E0658
//! The future of an `async` block has no name, and `impl Trait` is not allowed
//! as the value of an associated type on stable Rust.

use std::future::Future;

pub trait Handler {
    type Future: Future<Output = String>;
    fn call(self) -> Self::Future;
}

pub struct Hello;

// ANCHOR: impl
impl Handler for Hello {
    type Future = impl Future<Output = String>;

    fn call(self) -> Self::Future {
        async { String::from("hello") }
    }
}
// ANCHOR_END: impl
