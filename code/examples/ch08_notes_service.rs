// harness: run
//! A small notes service on mini-axum: three routes, shared state, handlers of
//! different shapes and return types.
//!
//! Run with: `cargo run --example ch08_notes_service`

use mini_axum::{Path, Request, Router, State, StatusCode, get};
use std::sync::{Arc, Mutex};

// ANCHOR: state
/// The application state: cloned into every handler that asks for it, so the
/// notes themselves live behind an `Arc`.
#[derive(Clone, Default)]
struct AppState {
    notes: Arc<Mutex<Vec<String>>>,
}
// ANCHOR_END: state

// ANCHOR: handlers
async fn health() -> &'static str {
    "ok"
}

async fn list(State(state): State<AppState>) -> String {
    let notes = state.notes.lock().unwrap();
    let lines: Vec<String> = notes
        .iter()
        .enumerate()
        .map(|(i, n)| format!("{}. {n}", i + 1))
        .collect();
    if lines.is_empty() {
        "no notes".to_string()
    } else {
        lines.join(" | ")
    }
}

async fn show(
    State(state): State<AppState>,
    Path(id): Path<usize>,
) -> Result<String, (StatusCode, String)> {
    let notes = state.notes.lock().unwrap();
    match id.checked_sub(1).and_then(|i| notes.get(i)) {
        Some(note) => Ok(note.clone()),
        None => Err((StatusCode::NOT_FOUND, format!("no note {id}"))),
    }
}

async fn create(State(state): State<AppState>, body: String) -> (StatusCode, String) {
    let mut notes = state.notes.lock().unwrap();
    notes.push(body);
    (StatusCode::CREATED, format!("note {}", notes.len()))
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: router
    let app = Router::new()
        .route("/health", get(health))
        .route("/notes", get(list).post(create))
        .route("/notes/{id}", get(show))
        .with_state(AppState::default());
    // ANCHOR_END: router

    // ANCHOR: requests
    let requests = [
        Request::get("/notes"),
        Request::post("/notes", "buy milk"),
        Request::post("/notes", "read chapter 8"),
        Request::get("/notes"),
        Request::get("/notes/2"),
        Request::get("/notes/9"),
        Request::get("/notes/two"),
        Request::new("DELETE", "/notes", ""),
        Request::get("/health"),
        Request::get("/nowhere"),
    ];
    for req in requests {
        let line = format!("{} {}", req.parts.method, req.parts.path);
        println!("{line:<16} -> {}", app.handle(req));
    }
    // ANCHOR_END: requests
}
