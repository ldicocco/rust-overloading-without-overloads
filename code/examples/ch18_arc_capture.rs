// harness: run
//! Shared mutable data in a handler closure: wrap it in `Arc`, so that cloning
//! the closure clones a pointer, not the data.
//!
//! Run with: `cargo run --example ch18_arc_capture`

use mini_axum::{Request, Router, post};
use std::sync::{Arc, Mutex};

fn main() {
    // ANCHOR: app
    let log = Arc::new(Mutex::new(Vec::<String>::new()));
    let reader = Arc::clone(&log);
    let app = Router::new().route(
        "/log",
        post(move |line: String| async move {
            log.lock().unwrap().push(line);
            "logged"
        })
        .get(move || async move { reader.lock().unwrap().join(", ") }),
    );
    // ANCHOR_END: app
    println!("{}", app.handle(Request::post("/log", "first")));
    println!("{}", app.handle(Request::post("/log", "second")));
    println!("{}", app.handle(Request::get("/log")));
}
