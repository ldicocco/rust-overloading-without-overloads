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
    let mut out = String::new();
    let mut word = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() || c == '_' || c == ':' {
            word.push(c);
        } else {
            out.push_str(word.rsplit("::").next().unwrap());
            word.clear();
            out.push(c);
        }
    }
    out.push_str(word.rsplit("::").next().unwrap());
    out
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
