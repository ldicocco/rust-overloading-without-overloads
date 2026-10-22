// harness: run
//! Two extractors written outside the framework: a user agent read from a
//! header, and an API key checked against the application state.
//!
//! Run with: `cargo run --example ch08_custom_extractors`

use mini_axum::{FromRequestParts, Parts, Request, Router, StatusCode, post};

#[derive(Clone)]
struct AppState {
    api_key: &'static str,
}

// ANCHOR: user_agent
/// The `User-Agent` header. Works with any state type.
struct UserAgent(String);

impl<S: Send + Sync> FromRequestParts<S> for UserAgent {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        match parts.header("user-agent") {
            Some(agent) => Ok(UserAgent(agent.to_string())),
            None => Err((StatusCode::BAD_REQUEST, "missing user agent")),
        }
    }
}
// ANCHOR_END: user_agent

// ANCHOR: api_key
/// Proof that the request carried the right API key. It holds no data, and
/// it needs a specific state type, so it implements the trait for that type
/// only.
struct ApiKey;

impl FromRequestParts<AppState> for ApiKey {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        match parts.header("x-api-key") {
            Some(key) if key == state.api_key => Ok(ApiKey),
            Some(_) => Err((StatusCode::UNAUTHORIZED, "wrong API key")),
            None => Err((StatusCode::UNAUTHORIZED, "missing API key")),
        }
    }
}
// ANCHOR_END: api_key

// ANCHOR: handler
async fn publish(_: ApiKey, UserAgent(agent): UserAgent, body: String) -> String {
    format!("published {body:?} from {agent}")
}
// ANCHOR_END: handler

fn main() {
    let app = Router::new()
        .route("/publish", post(publish))
        .with_state(AppState { api_key: "s3cret" });

    // ANCHOR: requests
    let requests = [
        Request::post("/publish", "hello")
            .header("x-api-key", "s3cret")
            .header("user-agent", "curl"),
        Request::post("/publish", "hello").header("x-api-key", "s3cret"),
        Request::post("/publish", "hello").header("x-api-key", "guess"),
        Request::post("/publish", "hello").header("user-agent", "curl"),
    ];
    for req in requests {
        println!("{}", app.handle(req));
    }
    // ANCHOR_END: requests
}
