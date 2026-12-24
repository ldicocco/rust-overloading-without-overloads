// harness: compile-fail E0277 workspace=ecosystem extern=bon
//! A required argument was never given.
use bon::builder;

#[builder]
pub fn connect(host: &str, #[builder(default = 8080)] port: u16) -> String {
    format!("{host}:{port}")
}

// ANCHOR: call
pub fn caller() -> String {
    connect().port(443).call()
}
// ANCHOR_END: call
