// harness: compile-fail E0277 extern=mini_axum
//! Asking about each argument separately names the one that is wrong.

use mini_axum::{FromRequest, FromRequestParts, Method, Path, State};

#[derive(Clone)]
pub struct AppState;

fn assert_parts<T: FromRequestParts<S>, S>() {}
fn assert_last<T: FromRequest<S, M>, S, M>() {}

// ANCHOR: checks
pub fn check_update_note() {
    assert_parts::<Method, AppState>();
    assert_parts::<Path<u32>, AppState>();
    assert_parts::<u32, AppState>();
    assert_last::<State<AppState>, AppState, _>();
}
// ANCHOR_END: checks
