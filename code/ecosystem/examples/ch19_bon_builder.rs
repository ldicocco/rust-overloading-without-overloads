// harness: run
//! `#[builder]` on a function (bon 3.11.0): named, optional and default
//! arguments, checked when the program is compiled.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_bon_builder`

use bon::builder;

// ANCHOR: connect
#[builder]
fn connect(
    host: &str,
    #[builder(default = 8080)] port: u16,
    timeout_ms: Option<u32>,
) -> String {
    match timeout_ms {
        Some(ms) => format!("{host}:{port} (timeout {ms} ms)"),
        None => format!("{host}:{port} (no timeout)"),
    }
}
// ANCHOR_END: connect

fn main() {
    // ANCHOR: calls
    println!("{}", connect().host("example.org").call());
    println!("{}", connect().host("example.org").port(443).call());
    // In any order, and without `Some`:
    println!("{}", connect().timeout_ms(500).host("example.org").call());
    // An `Option` that is already there goes through the `maybe_` setter:
    let configured: Option<u32> = None;
    println!(
        "{}",
        connect()
            .host("example.org")
            .maybe_timeout_ms(configured)
            .call()
    );
    // ANCHOR_END: calls
}
