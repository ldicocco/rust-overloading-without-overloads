// harness: run
//! Checking a handler's arguments one at a time: every check that compiles is
//! one argument cleared.
//!
//! Run with: `cargo run --example ch18_assert_extractor`

use mini_axum::{
    FromRequest, FromRequestParts, Method, Path, Request, Router, State, post,
};
use std::future::Future;

// ANCHOR: helpers
/// Compiles only if `T` can be extracted from the parts of a request, with
/// state `S`: the rule for every argument but the last.
fn assert_parts<T: FromRequestParts<S>, S>() {}

/// Compiles only if `T` can be the last argument, with either marker. `M` is
/// left to inference, which finds it when exactly one impl applies.
fn assert_last<T: FromRequest<S, M>, S, M>() {}

/// Compiles only if the future is `Send`.
fn assert_send<F: Future + Send>(_: F) {}
// ANCHOR_END: helpers

#[derive(Clone)]
struct AppState;

// ANCHOR: handler
async fn update_note(
    Method(method): Method,
    Path(id): Path<u32>,
    State(_): State<AppState>,
    body: String,
) -> String {
    format!("{method} note {id}: {body}")
}
// ANCHOR_END: handler

// ANCHOR: checks
#[allow(dead_code)]
fn check_update_note() {
    assert_parts::<Method, AppState>();
    assert_parts::<Path<u32>, AppState>();
    assert_parts::<State<AppState>, AppState>();
    assert_last::<String, AppState, _>();
    assert_send(update_note(
        Method(String::new()),
        Path(0),
        State(AppState),
        String::new(),
    ));
}
// ANCHOR_END: checks

fn main() {
    let app = Router::new()
        .route("/notes/{id}", post(update_note))
        .with_state(AppState);
    println!("{}", app.handle(Request::post("/notes/3", "call Bob")));
}
