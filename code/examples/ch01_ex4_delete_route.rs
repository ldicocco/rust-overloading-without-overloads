// harness: run
//! Exercise 1.4: a sixth handler shape: a route that deletes a note.
//!
//! Run with: `cargo run --example ch01_ex4_delete_route`

use mini_axum::{Path, Request, Router, State, StatusCode, delete, get};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct AppState {
    notes: Arc<Mutex<Vec<String>>>,
}

async fn list(State(state): State<AppState>) -> String {
    state.notes.lock().unwrap().join(", ")
}

async fn create(State(state): State<AppState>, body: String) -> StatusCode {
    state.notes.lock().unwrap().push(body);
    StatusCode::CREATED
}

// ANCHOR: solution
async fn remove(
    State(state): State<AppState>,
    Path(id): Path<usize>,
) -> Result<String, StatusCode> {
    let mut notes = state.notes.lock().unwrap();
    if id < notes.len() {
        Ok(format!("deleted {:?}", notes.remove(id)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

fn main() {
    let app = Router::new()
        .route("/notes", get(list).post(create))
        .route("/notes/{id}", delete(remove))
        .with_state(AppState::default());
    // ANCHOR_END: solution

    for request in [
        Request::post("/notes", "buy milk"),
        Request::post("/notes", "call Ada"),
        Request::new("DELETE", "/notes/0", ""),
        Request::new("DELETE", "/notes/5", ""),
        Request::get("/notes"),
    ] {
        let line = format!("{} {}", request.parts.method, request.parts.path);
        println!("{line:<16} -> {}", app.handle(request));
    }
}
