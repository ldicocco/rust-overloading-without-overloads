// harness: run
//! Two ways to make the `visits` handler `Send`: end the `Rc`'s life before the
//! `.await`, or use a thread-safe `Arc`.
//!
//! Run with: `cargo run --example ch09_send_fix`

use mini_axum::{Request, Router, get};
use std::rc::Rc;
use std::sync::Arc;

async fn audit() {}

// ANCHOR: scoped
async fn visits_scoped() -> String {
    let message = {
        let counter = Rc::new(41);
        format!("visits: {}", *counter + 1)
    }; // `counter` is dropped here, before the `.await`
    audit().await;
    message
}
// ANCHOR_END: scoped

// ANCHOR: arc
async fn visits_arc() -> String {
    let counter = Arc::new(41);
    audit().await;
    format!("visits: {}", *counter + 1)
}
// ANCHOR_END: arc

fn main() {
    let app = Router::new()
        .route("/scoped", get(visits_scoped))
        .route("/arc", get(visits_arc));
    println!("{}", app.handle(Request::get("/scoped")));
    println!("{}", app.handle(Request::get("/arc")));
}
