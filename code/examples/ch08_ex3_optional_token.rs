// harness: run
//! Exercise 3: an extractor that opts in to `Option<T>`. A missing header is
//! `None`; a malformed one is still rejected.
//!
//! Run with: `cargo run --example ch08_ex3_optional_token`

use mini_axum::{OptionalFromRequestParts, Parts, Request, Router, StatusCode, get};

// ANCHOR: solution
/// `Authorization: Bearer <token>`
struct Token(String);

impl<S: Send + Sync> OptionalFromRequestParts<S> for Token {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        let Some(value) = parts.header("authorization") else {
            return Ok(None);
        };
        match value.strip_prefix("Bearer ") {
            Some(token) => Ok(Some(Token(token.to_string()))),
            None => Err((StatusCode::BAD_REQUEST, "malformed authorization header")),
        }
    }
}

async fn whoami(token: Option<Token>) -> String {
    match token {
        Some(Token(t)) => format!("token {t}"),
        None => "anonymous".to_string(),
    }
}
// ANCHOR_END: solution

fn main() {
    let app = Router::new().route("/whoami", get(whoami));
    for req in [
        Request::get("/whoami").header("Authorization", "Bearer abc123"),
        Request::get("/whoami"),
        Request::get("/whoami").header("Authorization", "abc123"),
    ] {
        println!("{}", app.handle(req));
    }
}
