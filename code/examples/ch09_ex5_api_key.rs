// harness: run
//! Exercise 9.5: an async extractor that checks an API key and rejects the
//! request with 401 when it is missing or wrong.
//!
//! Run with: `cargo run --example ch09_ex5_api_key`

use mini_axum::{FromRequestParts, Parts, Request, Router, StatusCode, get};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A future that is not ready the first time it is polled: the "lookup".
struct NotYet(bool);

impl Future for NotYet {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

// ANCHOR: solution
struct ApiKey(String);

impl<S: Send + Sync> FromRequestParts<S> for ApiKey {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        let key = parts.header("x-api-key").map(str::to_string);
        NotYet(false).await; // pretend to ask a key store
        match key {
            Some(key) if key.starts_with("k-") => Ok(ApiKey(key)),
            Some(_) => Err((StatusCode::UNAUTHORIZED, "unknown key")),
            None => Err((StatusCode::UNAUTHORIZED, "missing key")),
        }
    }
}

async fn secret(ApiKey(key): ApiKey) -> String {
    format!("hello, holder of {key}")
}
// ANCHOR_END: solution

fn main() {
    let app = Router::new().route("/secret", get(secret));
    println!("{}", app.handle(Request::get("/secret")));
    println!(
        "{}",
        app.handle(Request::get("/secret").header("X-Api-Key", "nope"))
    );
    println!(
        "{}",
        app.handle(Request::get("/secret").header("X-Api-Key", "k-42"))
    );
}
