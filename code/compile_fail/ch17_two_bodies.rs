// harness: compile-fail E0277 extern=mini_axum
//! In mini-axum, as in axum, a body extractor in any position but the last is a
//! type error: `String` reads the body, so it is not a `FromRequestParts`.
use mini_axum::{Router, post};

// ANCHOR: handler
async fn both(first: String, second: String) -> String {
    format!("{first} {second}")
}

pub fn app() -> Router {
    Router::new().route("/", post(both))
}
// ANCHOR_END: handler
