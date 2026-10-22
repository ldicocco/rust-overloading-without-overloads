// harness: compile-fail E0277 extern=mini_axum
//! The body extractor `String` must be the last argument: in any other
//! position, an argument must be a parts extractor.
use mini_axum::{Method, Router, post};

// ANCHOR: bad
async fn echo(body: String, Method(method): Method) -> String {
    format!("{method} {body}")
}

pub fn app() -> Router {
    Router::new().route("/echo", post(echo))
}
// ANCHOR_END: bad
