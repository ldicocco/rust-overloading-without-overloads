// harness: run
//! Exercise 4: a type that is both kinds of extractor is ambiguous only in the
//! last position. Anywhere else, only `FromRequestParts` is required.
//!
//! Run with: `cargo run --example ch08_ex4_both_not_last`

use mini_axum::{FromRequest, FromRequestParts, Parts, Request, Router, post};
use std::convert::Infallible;

pub struct Length(pub usize);

impl<S: Send + Sync> FromRequestParts<S> for Length {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Length(parts.path.len()))
    }
}

impl<S: Send + Sync> FromRequest<S> for Length {
    type Rejection = Infallible;

    async fn from_request(req: Request, _: &S) -> Result<Self, Infallible> {
        Ok(Length(req.body.len()))
    }
}

// ANCHOR: solution
async fn path_length(Length(n): Length, body: String) -> String {
    format!("path length {n}, body {body:?}")
}
// ANCHOR_END: solution

fn main() {
    let app = Router::new().route("/length", post(path_length));
    println!("{}", app.handle(Request::post("/length", "hello")));
}
