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
