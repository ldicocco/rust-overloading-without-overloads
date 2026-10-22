// harness: compile-fail E0277 extern=mini_axum
//! Extractors are values built for each request: a handler cannot take a
//! reference.

use mini_axum::{Method, Router, get};

// ANCHOR: handler
async fn show(method: &Method) -> String {
    method.0.clone()
}
// ANCHOR_END: handler

pub fn app() -> Router {
    Router::new().route("/", get(show))
}
