// harness: compile-fail E0277 workspace=ecosystem extern=axum
//! The program of `ch08_body_not_last`, against axum 0.8.9.
use axum::{Router, http::Method, routing::post};

// ANCHOR: bad
async fn echo(body: String, method: Method) -> String {
    format!("{method} {body}")
}

pub fn app() -> Router {
    Router::new().route("/echo", post(echo))
}
// ANCHOR_END: bad
