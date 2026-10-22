// harness: run
//! Dependence as a feature: one extractor authenticates the request and leaves
//! the user's id in the parts for a later extractor. The order of the arguments
//! becomes a contract that the types do not show.
//!
//! Run with: `cargo run --example ch17_cooperating_extractors`

use mini_axum::{FromRequestParts, Parts, Request, Router, StatusCode, get};

type Rejection = (StatusCode, &'static str);

// ANCHOR: extractors
/// Checks the API key and records who the caller is, for later extractors.
/// (Real axum would use `Parts::extensions`, a map from types to values; the
/// miniature has no extensions, so it uses a header.)
struct Authenticated;

impl<S: Send + Sync> FromRequestParts<S> for Authenticated {
    type Rejection = Rejection;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Rejection> {
        let user = match parts.header("x-api-key") {
            Some("key-ada") => "ada",
            Some("key-bob") => "bob",
            _ => return Err((StatusCode::UNAUTHORIZED, "bad key")),
        };
        parts
            .headers
            .push(("x-user-id".to_string(), user.to_string()));
        Ok(Authenticated)
    }
}

/// The caller, as recorded by `Authenticated`. It relies on running after it.
struct UserId(String);

impl<S: Send + Sync> FromRequestParts<S> for UserId {
    type Rejection = Rejection;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Rejection> {
        match parts.header("x-user-id") {
            Some(user) => Ok(UserId(user.to_string())),
            None => Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "UserId before Authenticated",
            )),
        }
    }
}
// ANCHOR_END: extractors

// ANCHOR: handlers
async fn right_order(_: Authenticated, UserId(user): UserId) -> String {
    format!("hello, {user}")
}

async fn wrong_order(UserId(user): UserId, _: Authenticated) -> String {
    format!("hello, {user}")
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: main
    let app = Router::new()
        .route("/right", get(right_order))
        .route("/wrong", get(wrong_order));
    for (path, key) in [
        ("/right", "key-ada"),
        ("/right", "nope"),
        ("/wrong", "key-ada"),
    ] {
        let response = app.handle(Request::get(path).header("x-api-key", key));
        println!("{path:<7} {key:<8} -> {response}");
    }
    // ANCHOR_END: main
}
