// harness: run
//! Exercise 1: a body extractor that splits the body into lines.
//!
//! Run with: `cargo run --example ch08_ex1_lines`

use mini_axum::{FromRequest, Method, Request, Router, post};
use std::convert::Infallible;

// ANCHOR: solution
/// The non-empty lines of the body. It consumes the request, so it is a
/// `FromRequest` extractor (with the default marker, `ViaRequest`).
struct Lines(Vec<String>);

impl<S: Send + Sync> FromRequest<S> for Lines {
    type Rejection = Infallible;

    async fn from_request(req: Request, _: &S) -> Result<Self, Infallible> {
        let lines = req.body.lines().filter(|l| !l.trim().is_empty());
        Ok(Lines(lines.map(str::to_string).collect()))
    }
}

async fn count(Method(method): Method, Lines(lines): Lines) -> String {
    format!("{method}: {} lines, last {:?}", lines.len(), lines.last())
}
// ANCHOR_END: solution

fn main() {
    let app = Router::new().route("/count", post(count));
    println!(
        "{}",
        app.handle(Request::post("/count", "one\ntwo\n\nthree\n"))
    );
    println!("{}", app.handle(Request::post("/count", "")));
}
