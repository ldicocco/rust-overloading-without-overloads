// harness: run
//! Exercise 6: a closure that captures a value which is not `Clone` becomes
//! a valid handler when it captures an `Arc` of the value instead.
//!
//! Run with: `cargo run --example ch08_ex6_arc_capture`

use mini_axum::{Request, Router, get};
use std::sync::Arc;

pub struct Template(String);

impl Template {
    fn render(&self) -> String {
        self.0.replace("{name}", "world")
    }
}

// ANCHOR: solution
fn app() -> Router {
    let template = Arc::new(Template("hello, {name}".to_string()));
    Router::new().route("/", get(move || async move { template.render() }))
}
// ANCHOR_END: solution

fn main() {
    let app = app();
    println!("{}", app.handle(Request::get("/")));
    println!("{}", app.handle(Request::get("/")));
}
