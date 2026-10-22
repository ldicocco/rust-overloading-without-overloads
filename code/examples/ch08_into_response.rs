// harness: run
//! Handlers may return any type that implements `IntoResponse`: overloading on
//! the return type.
//!
//! Run with: `cargo run --example ch08_into_response`

use mini_axum::{Request, Response, Router, StatusCode, get};

// ANCHOR: handlers
async fn text() -> &'static str {
    "a static string"
}

async fn owned() -> String {
    format!("{} + {} = {}", 2, 2, 2 + 2)
}

async fn nothing() {}

async fn status() -> StatusCode {
    StatusCode::UNAUTHORIZED
}

async fn created() -> (StatusCode, String) {
    (StatusCode::CREATED, "made it".to_string())
}

async fn maybe() -> Result<&'static str, (StatusCode, &'static str)> {
    Err((StatusCode::BAD_REQUEST, "not today"))
}

async fn manual() -> Response {
    let mut response = Response::new(StatusCode::OK, "built by hand");
    response
        .headers
        .push(("x-handmade".to_string(), "yes".to_string()));
    response
}
// ANCHOR_END: handlers

fn main() {
    let app = Router::new()
        .route("/text", get(text))
        .route("/owned", get(owned))
        .route("/nothing", get(nothing))
        .route("/status", get(status))
        .route("/created", get(created))
        .route("/maybe", get(maybe))
        .route("/manual", get(manual));
    for path in [
        "/text", "/owned", "/nothing", "/status", "/created", "/maybe", "/manual",
    ] {
        let response = app.handle(Request::get(path));
        println!("{path:<9} -> {response} {:?}", response.headers);
    }
}
