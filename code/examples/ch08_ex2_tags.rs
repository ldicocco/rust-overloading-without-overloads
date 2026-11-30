// harness: run
//! Exercise 2: the tags of four handlers in a router whose state is
//! `AppState`.
//!
//! Run with: `cargo run --example ch08_ex2_tags`

use mini_axum::{Handler, Method, Path, State};
use std::any::type_name;

#[derive(Clone)]
struct AppState;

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

// ANCHOR: solution
async fn f(Method(m): Method, Path(id): Path<u32>) -> String {
    format!("{m} {id}")
}

async fn g(Path(id): Path<u32>, body: String) -> String {
    format!("{id} {body}")
}

async fn h(State(_): State<AppState>) {}

fn main() {
    println!("f      {}", tag_of::<_, AppState, _>(&f));
    println!("g      {}", tag_of::<_, AppState, _>(&g));
    println!("h      {}", tag_of::<_, AppState, _>(&h));
    println!("\"hi\"   {}", tag_of::<_, AppState, _>(&"hi"));
}
// ANCHOR_END: solution
