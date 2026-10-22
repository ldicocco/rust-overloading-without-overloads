// harness: run
//! Exercise 18.4: two ways to give a handler data from a local variable: move
//! an owned `String` in (cloned for every request), or an `Arc<str>` (only the
//! pointer is cloned).
//!
//! Run with: `cargo run --example ch18_ex4_owned_capture`

use mini_axum::{Request, Router, get};
use std::sync::Arc;

fn main() {
    // ANCHOR: solution
    let motd = String::from("welcome");
    let shared: Arc<str> = Arc::from(motd.as_str());
    let app = Router::new()
        .route("/owned", get(move || async move { motd.to_uppercase() }))
        .route("/shared", get(move || async move { shared.to_uppercase() }));
    // ANCHOR_END: solution
    println!("{}", app.handle(Request::get("/owned")));
    println!("{}", app.handle(Request::get("/shared")));
}
