// harness: compile-fail E0277 extern=mini_axum
//! Seventeen extractors: one more than the largest arity with an impl.
use mini_axum::{Method, Router, get};

// ANCHOR: bad
#[allow(clippy::too_many_arguments)]
async fn seventeen(
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
    _: Method,
) -> &'static str {
    "too many"
}

pub fn app() -> Router {
    Router::new().route("/", get(seventeen))
}
// ANCHOR_END: bad
