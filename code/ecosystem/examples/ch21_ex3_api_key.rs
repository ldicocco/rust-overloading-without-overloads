// harness: run
//! Chapter 21, Exercise 3: the `ApiKey` extractor of Chapter 16, for real axum.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_ex3_api_key`

// ANCHOR: solution
use axum::extract::FromRequestParts;
use axum::http::{StatusCode, request::Parts};

struct ApiKey(String);

impl<S: Send + Sync> FromRequestParts<S> for ApiKey {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        let key = parts.headers.get("x-api-key");
        match key.and_then(|value| value.to_str().ok()) {
            Some(key) => Ok(ApiKey(key.to_string())),
            None => Err((StatusCode::UNAUTHORIZED, "missing key")),
        }
    }
}

async fn admin(ApiKey(key): ApiKey) -> String {
    format!("welcome, {key}")
}
// ANCHOR_END: solution

fn main() {
    use axum::{Router, body::Body, http::Request, routing::get};
    use tower::ServiceExt;

    let app: Router = Router::new().route("/admin", get(admin));
    let requests = [
        Request::get("/admin").header("x-api-key", "s3cret"),
        Request::get("/admin"),
    ];
    for request in requests {
        let request = request.body(Body::empty()).expect("a valid request");
        let line = mini_axum::block_on(async {
            let Ok(response) = app.clone().oneshot(request).await;
            let status = response.status().as_u16();
            let body = axum::body::to_bytes(response.into_body(), 1024).await;
            format!(
                "{status} {}",
                String::from_utf8_lossy(&body.expect("a short body"))
            )
        });
        println!("{line}");
    }
}
