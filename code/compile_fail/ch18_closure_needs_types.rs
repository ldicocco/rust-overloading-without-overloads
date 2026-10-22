// harness: compile-fail E0283 extern=mini_axum
//! A closure's parameter types are not inferred from a `Handler` bound.

use mini_axum::{Path, Router, get};

// ANCHOR: app
pub fn app() -> Router {
    Router::new().route(
        "/notes/{id}",
        get(|Path(id)| async move { format!("note {id}") }),
    )
}
// ANCHOR_END: app
