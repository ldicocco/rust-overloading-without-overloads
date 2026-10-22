// harness: compile-fail E0210 extern=mini_axum
//! Another crate can add extractors to mini-axum, but not new kinds of
//! handler: an impl of the foreign trait `Handler` for every `F` is not ours to
//! write, even with a tag type of our own.
use mini_axum::{Handler, Request, Response};
use std::future::{Ready, ready};

// ANCHOR: shape
/// Our own tag: handlers that take the raw request.
pub enum RawRequest {}

impl<F, S> Handler<RawRequest, S> for F
where
    F: FnOnce(Request) -> Response + Clone + Send + Sync + 'static,
{
    type Future = Ready<Response>;

    fn call(self, req: Request, _state: S) -> Self::Future {
        ready(self(req))
    }
}
// ANCHOR_END: shape
