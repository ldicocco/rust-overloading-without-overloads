// harness: compile-fail E0277 extern=mini_axum
//! `u32` is neither kind of extractor; `Path<u32>` would be.
use mini_axum::{Router, get};

// ANCHOR: bad
async fn show(id: u32) -> String {
    format!("note {id}")
}

pub fn app() -> Router {
    Router::new().route("/notes/{id}", get(show))
}
// ANCHOR_END: bad
