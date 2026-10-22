// harness: run
//! Exercise 16.3: the tag of a three-argument mini-axum handler.
//!
//! Run with: `cargo run --example ch16_ex3_predict_tag`

use mini_axum::{Handler, Path, State};
use mini_bevy::short_type_name;

fn tag_of<T, S, H: Handler<T, S>>(_: &H) -> String {
    short_type_name::<T>()
}

#[derive(Clone)]
struct AppState;

// ANCHOR: solution
async fn update(
    State(_): State<AppState>,
    Path(id): Path<u32>,
    body: String,
) -> String {
    format!("{id}: {body}")
}
// ANCHOR_END: solution

fn main() {
    println!("{}", tag_of::<_, AppState, _>(&update));
}
