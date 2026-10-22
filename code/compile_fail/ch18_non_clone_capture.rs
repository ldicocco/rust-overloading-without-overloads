// harness: compile-fail E0277 extern=mini_axum
//! A closure that captures a value that is not `Clone` is not `Clone`, and
//! handlers must be.

use mini_axum::{Router, post};
use std::sync::Mutex;

// ANCHOR: app
pub fn app() -> Router {
    let log = Mutex::new(Vec::<String>::new());
    Router::new().route(
        "/log",
        post(move |line: String| async move {
            log.lock().unwrap().push(line);
            "logged"
        }),
    )
}
// ANCHOR_END: app
