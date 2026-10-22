// harness: compile-fail E0597 extern=mini_axum
//! A handler is stored in the router for as long as the router lives, so it
//! cannot borrow a local variable.

use mini_axum::{Router, get};

// ANCHOR: app
pub fn app() -> Router {
    let motd = String::from("welcome");
    let motd_ref: &str = &motd;
    Router::new().route("/motd", get(move || async move { motd_ref.to_uppercase() }))
}
// ANCHOR_END: app
