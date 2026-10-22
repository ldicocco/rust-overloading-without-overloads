// harness: compile-fail E0277 extern=mini_axum
//! A plain `fn` is not a handler: the blanket impls want a function that
//! returns a future.

use mini_axum::{Router, get};

// ANCHOR: handler
fn hello() -> &'static str {
    "hello"
}
// ANCHOR_END: handler

pub fn app() -> Router {
    Router::new().route("/", get(hello))
}
