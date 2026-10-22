// harness: run
//! Named, defaulted arguments: a struct with `Default` and struct update
//! syntax, and a builder.
//!
//! Run with: `cargo run --example ch03_defaults_and_builders`

use std::time::Duration;

// ANCHOR: options
#[derive(Debug, Clone)]
struct ConnectOptions {
    port: u16,
    timeout: Duration,
    retries: u32,
    tls: bool,
}

impl Default for ConnectOptions {
    fn default() -> Self {
        ConnectOptions {
            port: 80,
            timeout: Duration::from_secs(30),
            retries: 3,
            tls: false,
        }
    }
}

fn connect(host: &str, options: ConnectOptions) -> String {
    let ConnectOptions {
        port,
        timeout,
        retries,
        tls,
    } = options;
    let scheme = if tls { "https" } else { "http" };
    format!("{scheme}://{host}:{port} (timeout {timeout:?}, {retries} retries)")
}
// ANCHOR_END: options

// ANCHOR: builder
struct Connect {
    host: String,
    options: ConnectOptions,
}

impl Connect {
    fn to(host: &str) -> Connect {
        Connect {
            host: host.to_string(),
            options: ConnectOptions::default(),
        }
    }
    fn port(mut self, port: u16) -> Connect {
        self.options.port = port;
        self
    }
    fn tls(mut self) -> Connect {
        self.options.tls = true;
        self.options.port = 443;
        self
    }
    fn run(self) -> String {
        connect(&self.host, self.options)
    }
}
// ANCHOR_END: builder

fn main() {
    // ANCHOR: calls
    println!("{}", connect("example.org", ConnectOptions::default()));
    println!(
        "{}",
        connect(
            "example.org",
            ConnectOptions {
                port: 8080,
                ..Default::default()
            }
        )
    );
    println!(
        "{}",
        connect(
            "example.org",
            ConnectOptions {
                retries: 0,
                tls: true,
                ..Default::default()
            }
        )
    );

    println!("{}", Connect::to("example.org").run());
    println!("{}", Connect::to("example.org").tls().run());
    println!("{}", Connect::to("example.org").port(8080).run());
    // ANCHOR_END: calls
}
