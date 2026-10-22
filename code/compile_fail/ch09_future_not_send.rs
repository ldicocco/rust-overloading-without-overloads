// harness: compile-fail "future cannot be sent between threads safely"
//! Checking the handler's future directly shows why it is not `Send`.

use std::future::Future;
use std::rc::Rc;

async fn audit() {}

async fn visits() -> String {
    let counter = Rc::new(41);
    audit().await;
    format!("visits: {}", *counter + 1)
}

// ANCHOR: check
fn require_send<F: Future + Send>(_: F) {}

pub fn check() {
    require_send(visits());
}
// ANCHOR_END: check
