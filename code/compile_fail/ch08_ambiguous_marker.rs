// harness: compile-fail E0283 extern=mini_axum
//! A type that is both a parts extractor and a body extractor implements
//! `FromRequest<S, M>` for two markers, so the marker of a handler that takes
//! it last cannot be inferred.
use mini_axum::{FromRequest, FromRequestParts, Parts, Request, Router, post};
use std::convert::Infallible;

// ANCHOR: both
/// The request's length: of the path, from the parts; of the body, from the
/// whole request.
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
// ANCHOR_END: both

// ANCHOR: bad
async fn length(Length(n): Length) -> String {
    n.to_string()
}

pub fn app() -> Router {
    Router::new().route("/length", post(length))
}
// ANCHOR_END: bad
