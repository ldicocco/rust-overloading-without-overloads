// harness: run
//! dptree 0.5.1 injects arguments by type from a run-time container: a missing
//! dependency compiles, and panics when the handler is checked or called.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_dptree`

use dptree::prelude::*;
use mini_axum::block_on;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone)]
struct Config {
    name: &'static str,
}
#[derive(Clone)]
struct Pool {
    size: u32,
}

// ANCHOR: handler
async fn report(config: Config, pool: Pool) -> String {
    format!("{}: {} connections", config.name, pool.size)
}
// ANCHOR_END: handler

fn main() {
    std::panic::set_hook(Box::new(|_| {})); // the panics below are part of the show

    // ANCHOR: dispatch
    let handler: Handler<'static, String> = dptree::entry()
        .filter(|pool: Pool| pool.size > 0)
        .endpoint(report);

    let deps = dptree::deps![Pool { size: 4 }, Config { name: "demo" }];
    println!("{:?}", block_on(handler.dispatch(deps)));
    // ANCHOR_END: dispatch

    // ANCHOR: missing
    let incomplete = dptree::deps![Pool { size: 4 }];
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        block_on(handler.dispatch(incomplete.clone()))
    }));
    println!("dispatch: {}", panic_text(outcome));

    let outcome = catch_unwind(AssertUnwindSafe(|| {
        dptree::type_check(handler.sig(), &incomplete, &[]);
    }));
    println!("type_check: {}", panic_text(outcome));
    // ANCHOR_END: missing
}

/// The first line of a panic message.
fn panic_text<T>(outcome: std::thread::Result<T>) -> String {
    match outcome {
        Ok(_) => "no panic".to_string(),
        Err(payload) => payload
            .downcast_ref::<String>()
            .map_or("a panic", String::as_str)
            .to_string(),
    }
}
