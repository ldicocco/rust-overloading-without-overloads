// harness: run
//! Every `async fn` returns its own anonymous future type, so `Handler` names
//! its future with an associated type, and mini-axum boxes it.
//!
//! Run with: `cargo run --example ch09_handler_future`

use mini_axum::{Handler, Request, block_on};
use std::any::type_name;
use std::future::Future;

// ANCHOR: two_fns
async fn hello() -> &'static str {
    "hello"
}

async fn word_count(body: String) -> String {
    body.split_whitespace().count().to_string()
}
// ANCHOR_END: two_fns

// ANCHOR: helpers
/// The type of a future, as the compiler names it.
fn future_type<F: Future>(_: &F) -> &'static str {
    type_name::<F>()
}

/// The type of the future that `Handler::call` returns for `handler`.
fn handler_future_type<H: Handler<T, ()>, T>(_: &H) -> &'static str {
    type_name::<H::Future>()
}
// ANCHOR_END: helpers

fn main() {
    // ANCHOR: anonymous
    let a = hello();
    let b = word_count(String::from("one two three"));
    println!("hello()      returns {}", future_type(&a));
    println!("word_count() returns {}", future_type(&b));
    // ANCHOR_END: anonymous

    // ANCHOR: boxed
    println!(
        "Handler::Future of hello:      {}",
        handler_future_type(&hello)
    );
    println!(
        "Handler::Future of word_count: {}",
        handler_future_type(&word_count)
    );
    println!(
        "Handler::Future of \"pong\":     {}",
        handler_future_type(&"pong")
    );
    // ANCHOR_END: boxed

    // ANCHOR: call
    let future = Handler::call(word_count, Request::post("/", "a b c d"), ());
    let response = block_on(future);
    println!("calling the handler by hand: {response}");
    // ANCHOR_END: call
    drop((a, b));
}
