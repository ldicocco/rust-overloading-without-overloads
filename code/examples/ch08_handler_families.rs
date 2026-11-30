// harness: run
//! The three families of handler impls in mini-axum (as in axum), and the tag
//! the compiler infers for each handler.
//!
//! Run with: `cargo run --example ch08_handler_families`

use mini_axum::{
    Handler, Headers, Method, Path, Request, Router, StatusCode, get, post,
};
use std::any::type_name;

// ANCHOR: tag_of
/// The tag of `handler` in a router whose state is `S`.
fn tag_of<T, S, H: Handler<T, S>>(_handler: &H) -> String {
    short(type_name::<T>())
}

/// `type_name` without module paths.
fn short(name: &str) -> String {
    let in_path = |c: char| c.is_alphanumeric() || c == '_' || c == ':';
    // Pieces such as `mini_axum::extract::Path<` and `u32>`: a path, then at
    // most one other character. Keep the last segment of each path.
    name.split_inclusive(|c| !in_path(c))
        .flat_map(|piece| {
            let path = piece.trim_end_matches(|c| !in_path(c));
            let last = path.rsplit_once("::").map_or(path, |(_, last)| last);
            [last, &piece[path.len()..]]
        })
        .collect()
}
// ANCHOR_END: tag_of

// ANCHOR: handlers
async fn hello() -> &'static str {
    "hello"
}

async fn method(Method(m): Method) -> String {
    m
}

async fn echo(Method(m): Method, body: String) -> String {
    format!("{m} {body}")
}

async fn both(Method(m): Method, Headers(h): Headers) -> String {
    format!("{m} with {} headers", h.len())
}

async fn item(Path(id): Path<u32>, body: String) -> String {
    format!("item {id}: {body}")
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: tags
    println!("hello    {}", tag_of::<_, (), _>(&hello));
    println!("method   {}", tag_of::<_, (), _>(&method));
    println!("echo     {}", tag_of::<_, (), _>(&echo));
    println!("both     {}", tag_of::<_, (), _>(&both));
    println!("item     {}", tag_of::<_, (), _>(&item));
    println!("\"pong\"   {}", tag_of::<_, (), _>(&"pong"));
    // ANCHOR_END: tags

    // ANCHOR: values
    let app = Router::new()
        .route("/ping", get("pong"))
        .route("/teapot", get((StatusCode(418), "short and stout")))
        .route("/echo", post(echo));
    for req in [
        Request::get("/ping"),
        Request::get("/teapot"),
        Request::post("/echo", "hi"),
    ] {
        println!("{}", app.handle(req));
    }
    // ANCHOR_END: values
}
