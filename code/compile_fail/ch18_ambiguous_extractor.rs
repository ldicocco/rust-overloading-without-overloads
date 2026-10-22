// harness: compile-fail E0283 extern=mini_axum
//! A type that is both a parts extractor and a body extractor gives the last
//! argument two possible markers.

use mini_axum::{FromRequest, FromRequestParts, Parts, Request, Router, get};
use std::convert::Infallible;

// ANCHOR: both
/// The request's content type: from the headers, or sniffed from the body.
pub struct ContentType(pub String);

impl<S: Send + Sync> FromRequestParts<S> for ContentType {
    type Rejection = Infallible;
    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(ContentType(
            parts.header("content-type").unwrap_or("").to_string(),
        ))
    }
}

impl<S: Send + Sync> FromRequest<S> for ContentType {
    type Rejection = Infallible;
    async fn from_request(req: Request, _: &S) -> Result<Self, Infallible> {
        let sniffed = if req.body.starts_with('{') {
            "json"
        } else {
            "text"
        };
        Ok(ContentType(sniffed.to_string()))
    }
}
// ANCHOR_END: both

async fn kind(ContentType(kind): ContentType) -> String {
    kind
}

pub fn app() -> Router {
    Router::new().route("/kind", get(kind))
}
