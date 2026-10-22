// harness: compile-fail E0277 extern=mini_axum
//! One argument of four is not an extractor, and the error does not say which.

use mini_axum::{Method, Path, Router, State, get};

#[derive(Clone)]
pub struct AppState;

// ANCHOR: handler
async fn update_note(
    Method(method): Method,
    Path(id): Path<u32>,
    version: u32,
    State(_): State<AppState>,
) -> String {
    format!("{method} note {id} at version {version}")
}
// ANCHOR_END: handler

pub fn app() -> Router {
    Router::new()
        .route("/notes/{id}", get(update_note))
        .with_state(AppState)
}
