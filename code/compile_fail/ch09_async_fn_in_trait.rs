// harness: compile-fail E0277
//! With `async fn` in a trait, generic code cannot know whether the future is
//! `Send`.

use std::future::Future;

// ANCHOR: trait
pub trait Extract: Sized {
    async fn extract(input: &str) -> Option<Self>;
}
// ANCHOR_END: trait

fn require_send<F: Future + Send>(_: F) {}

// ANCHOR: caller
pub fn caller<E: Extract>() {
    require_send(E::extract("42"));
}
// ANCHOR_END: caller
