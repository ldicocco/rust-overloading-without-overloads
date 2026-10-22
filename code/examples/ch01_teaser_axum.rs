// harness: run
//! A preview of Part III: one function, `get` (or `post`), accepts handlers of
//! five different shapes, and the router stores them side by side.
//!
//! Run with: `cargo run --example ch01_teaser_axum`

use mini_axum::{Path, Request, Router, State, StatusCode, get};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct AppState {
    notes: Arc<Mutex<Vec<String>>>,
}

// ANCHOR: handlers
// No arguments.
async fn health() -> &'static str {
    "ok"
}

// One argument: the shared state.
async fn list(State(state): State<AppState>) -> String {
    state.notes.lock().unwrap().join(", ")
}

// Two arguments: the state and a parameter taken from the path.
async fn show(
    State(state): State<AppState>,
    Path(id): Path<usize>,
) -> Result<String, (StatusCode, &'static str)> {
    let notes = state.notes.lock().unwrap();
    notes
        .get(id)
        .cloned()
        .ok_or((StatusCode::NOT_FOUND, "no such note"))
}

// Two arguments again, but the second one consumes the request's body.
async fn create(State(state): State<AppState>, body: String) -> (StatusCode, String) {
    let mut notes = state.notes.lock().unwrap();
    notes.push(body);
    (StatusCode::CREATED, format!("note {}", notes.len() - 1))
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: router
    let app = Router::new()
        .route("/health", get(health))
        .route("/notes", get(list).post(create))
        .route("/notes/{id}", get(show))
        .route("/version", get("0.1.0")) // not even a function: a value
        .with_state(AppState::default());
    // ANCHOR_END: router

    let requests = [
        Request::get("/health"),
        Request::post("/notes", "buy milk"),
        Request::post("/notes", "call Ada"),
        Request::get("/notes"),
        Request::get("/notes/1"),
        Request::get("/notes/7"),
        Request::get("/version"),
    ];
    for request in requests {
        let line = format!("{} {}", request.parts.method, request.parts.path);
        println!("{line:<16} -> {}", app.handle(request));
    }
}
