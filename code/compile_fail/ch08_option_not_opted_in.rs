// harness: compile-fail E0277 extern=mini_axum
//! `Option<T>` is an extractor only when `T` implements
//! `OptionalFromRequestParts`, and `Method` does not.
use mini_axum::{Method, Router, get};

// ANCHOR: bad
async fn method(method: Option<Method>) -> String {
    match method {
        Some(Method(m)) => m,
        None => "no method?".to_string(),
    }
}

pub fn app() -> Router {
    Router::new().route("/", get(method))
}
// ANCHOR_END: bad
