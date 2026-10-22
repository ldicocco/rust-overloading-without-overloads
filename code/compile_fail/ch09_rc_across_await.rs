// harness: compile-fail E0277 extern=mini_axum
//! A handler whose future holds an `Rc` across an `.await` is not `Send`, so
//! it is not a `Handler`.

use mini_axum::{Router, get};
use std::rc::Rc;

async fn audit() {}

// ANCHOR: handler
async fn visits() -> String {
    let counter = Rc::new(41);
    audit().await;
    format!("visits: {}", *counter + 1)
}
// ANCHOR_END: handler

pub fn app() -> Router {
    Router::new().route("/visits", get(visits))
}
