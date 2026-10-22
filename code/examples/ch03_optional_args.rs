// harness: run
//! Arguments that can be left out: `Option<T>` parameters, and
//! `impl Into<Option<T>>` parameters that also accept a plain `T`.
//!
//! Run with: `cargo run --example ch03_optional_args`

use std::time::Duration;

// ANCHOR: option
fn connect(host: &str, port: Option<u16>, timeout: Option<Duration>) -> String {
    let port = port.unwrap_or(80);
    let timeout = timeout.unwrap_or(Duration::from_secs(30));
    format!("{host}:{port} (timeout {timeout:?})")
}
// ANCHOR_END: option

// ANCHOR: into_option
fn connect2(
    host: &str,
    port: impl Into<Option<u16>>,
    timeout: impl Into<Option<Duration>>,
) -> String {
    connect(host, port.into(), timeout.into())
}
// ANCHOR_END: into_option

fn main() {
    // ANCHOR: calls
    println!("{}", connect("example.org", None, None));
    println!("{}", connect("example.org", Some(8080), None));

    println!("{}", connect2("example.org", None, None));
    println!("{}", connect2("example.org", 8080, None));
    println!("{}", connect2("example.org", 8080, Duration::from_secs(5)));
    println!(
        "{}",
        connect2("example.org", Some(8443), Some(Duration::from_millis(250)))
    );
    // ANCHOR_END: calls
}
