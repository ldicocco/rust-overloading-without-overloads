// harness: run
//! Exercise 16.5: a new kind of handler for mini-axum, added from outside the
//! crate by wrapping the function in a local type.
//!
//! Run with: `cargo run --example ch16_ex5_wrapper_shape`

use mini_axum::{Handler, Request, Response, Router, StatusCode, get};
use std::future::{Ready, ready};

// ANCHOR: solution
/// Our tag, and our wrapper: the wrapper is a local type, so it can be the
/// `Self` type of an impl of the foreign trait `Handler`.
pub enum RawRequest {}

#[derive(Clone)]
pub struct Raw<F>(pub F);

impl<F, S> Handler<RawRequest, S> for Raw<F>
where
    F: FnOnce(Request) -> Response + Clone + Send + Sync + 'static,
{
    type Future = Ready<Response>;

    fn call(self, req: Request, _state: S) -> Self::Future {
        ready((self.0)(req))
    }
}
// ANCHOR_END: solution

fn main() {
    // ANCHOR: usage
    let app = Router::new().route(
        "/raw/{anything}",
        get(Raw(|req: Request| {
            Response::new(StatusCode::OK, req.parts.path)
        })),
    );
    println!("{}", app.handle(Request::get("/raw/xyz")));
    // ANCHOR_END: usage
}
