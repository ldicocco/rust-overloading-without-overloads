// harness: run
//! Exercise 17.1: an extractor that counts how many times it has been extracted
//! from the same request, through a header it rewrites.
//!
//! Run with: `cargo run --example ch17_ex1_counting_extractor`

use mini_axum::{FromRequestParts, Parts, Request, Router, get};
use std::convert::Infallible;

// ANCHOR: solution
/// The number of `Seen` extractors that ran before this one, plus one.
struct Seen(u32);

impl<S: Send + Sync> FromRequestParts<S> for Seen {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let count = parts
            .header("x-seen")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
            + 1;
        parts.headers.retain(|(k, _)| k != "x-seen");
        parts
            .headers
            .push(("x-seen".to_string(), count.to_string()));
        Ok(Seen(count))
    }
}

async fn three(Seen(a): Seen, Seen(b): Seen, Seen(c): Seen) -> String {
    format!("{a} {b} {c}")
}
// ANCHOR_END: solution

fn main() {
    let app = Router::new().route("/", get(three));
    println!("{}", app.handle(Request::get("/")));
    println!("{}", app.handle(Request::get("/").header("x-seen", "10")));
}
