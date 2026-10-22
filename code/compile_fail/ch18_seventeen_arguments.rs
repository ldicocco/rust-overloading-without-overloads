// harness: compile-fail E0277 extern=mini_axum
//! There is no impl for seventeen arguments.

use mini_axum::{Method, Router, get};

// ANCHOR: handler
#[rustfmt::skip]
async fn too_many(
    _: Method, _: Method, _: Method, _: Method, _: Method, _: Method,
    _: Method, _: Method, _: Method, _: Method, _: Method, _: Method,
    _: Method, _: Method, _: Method, _: Method, _: Method,
) -> &'static str {
    "seventeen"
}
// ANCHOR_END: handler

pub fn app() -> Router {
    Router::new().route("/", get(too_many))
}
