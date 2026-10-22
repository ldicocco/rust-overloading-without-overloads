// harness: run
//! Async closures (stable since Rust 1.85) as handlers.
//!
//! Run with: `cargo run --example ch09_async_closure`

use mini_axum::{Path, Request, Router, get};

fn main() {
    let greeting = String::from("Hello");
    let app = Router::new()
        // ANCHOR: closures
        // A closure that returns an async block: the classic form.
        .route(
            "/classic/{id}",
            get(|Path(id): Path<u32>| async move { format!("note {id}") }),
        )
        // An async closure: the same handler, written as one closure.
        .route(
            "/async/{id}",
            get(async |Path(id): Path<u32>| format!("note {id}")),
        )
        // An async closure that captures a value by `move`.
        .route(
            "/greet/{name}",
            get(async move |Path(name): Path<String>| format!("{greeting}, {name}!")),
        );
    // ANCHOR_END: closures
    for uri in ["/classic/7", "/async/7", "/greet/Ada"] {
        println!("{uri:<12} -> {}", app.handle(Request::get(uri)));
    }
}
