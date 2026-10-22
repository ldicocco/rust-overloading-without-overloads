// harness: run
//! Overloading on the number of arguments, by taking one argument whose type
//! may be a tuple.
//!
//! Run with: `cargo run --example ch03_tuple_arguments`

use std::time::Duration;

#[derive(Debug)]
struct Endpoint {
    host: String,
    port: u16,
    timeout: Duration,
}

// ANCHOR: trait
/// Everything `connect` accepts.
trait IntoEndpoint {
    fn into_endpoint(self) -> Endpoint;
}

/// `connect("example.org")`
impl IntoEndpoint for &str {
    fn into_endpoint(self) -> Endpoint {
        (self, 80).into_endpoint()
    }
}

/// `connect(("example.org", 8080))`
impl IntoEndpoint for (&str, u16) {
    fn into_endpoint(self) -> Endpoint {
        (self.0, self.1, Duration::from_secs(30)).into_endpoint()
    }
}

/// `connect(("example.org", 8080, Duration::from_secs(5)))`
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

fn connect(target: impl IntoEndpoint) -> String {
    let Endpoint {
        host,
        port,
        timeout,
    } = target.into_endpoint();
    format!("{host}:{port} (timeout {timeout:?})")
}
// ANCHOR_END: trait

fn main() {
    // ANCHOR: calls
    println!("{}", connect("example.org"));
    println!("{}", connect(("example.org", 8080)));
    println!("{}", connect(("example.org", 8080, Duration::from_secs(5))));
    // ANCHOR_END: calls
}
