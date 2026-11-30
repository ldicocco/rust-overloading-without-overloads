// harness: run
//! Exercise 3.3: two more shapes for `connect`.
//!
//! Run with: `cargo run --example ch03_ex3_more_endpoints`

use std::time::Duration;

#[derive(Debug)]
struct Endpoint {
    host: String,
    port: u16,
    timeout: Duration,
}

trait IntoEndpoint {
    fn into_endpoint(self) -> Endpoint;
}

impl IntoEndpoint for &str {
    fn into_endpoint(self) -> Endpoint {
        (self, 80).into_endpoint()
    }
}

impl IntoEndpoint for (&str, u16) {
    fn into_endpoint(self) -> Endpoint {
        (self.0, self.1, Duration::from_secs(30)).into_endpoint()
    }
}

impl IntoEndpoint for (&str, u16, Duration) {
    fn into_endpoint(self) -> Endpoint {
        let (host, port, timeout) = self;
        Endpoint {
            host: host.to_string(),
            port,
            timeout,
        }
    }
}

// ANCHOR: solution
/// `connect(("example.org".to_string(), 8080))`
impl IntoEndpoint for (String, u16) {
    fn into_endpoint(self) -> Endpoint {
        (self.0.as_str(), self.1).into_endpoint()
    }
}

/// `connect(3000)`: a port on this machine.
impl IntoEndpoint for u16 {
    fn into_endpoint(self) -> Endpoint {
        ("localhost", self).into_endpoint()
    }
}
// ANCHOR_END: solution

fn connect(target: impl IntoEndpoint) -> String {
    let Endpoint {
        host,
        port,
        timeout,
    } = target.into_endpoint();
    format!("{host}:{port} (timeout {timeout:?})")
}

fn main() {
    // ANCHOR: calls
    let host = String::from("example.org");
    println!("{}", connect((host, 8080)));
    // No suffix needed: of all the impls, only the one for `u16` can apply to an
    // integer literal.
    println!("{}", connect(3000));
    // ANCHOR_END: calls
}
