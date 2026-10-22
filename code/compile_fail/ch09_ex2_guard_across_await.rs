// harness: compile-fail "future cannot be sent between threads safely"
//! Exercise 9.2: a `MutexGuard` held across an `.await`.

use std::future::Future;
use std::sync::Mutex;

static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

async fn audit() {}

// ANCHOR: handler
async fn add_note(text: String) -> usize {
    let mut notes = NOTES.lock().unwrap();
    notes.push(text);
    audit().await;
    notes.len()
}
// ANCHOR_END: handler

fn require_send<F: Future + Send>(_: F) {}

pub fn check() {
    require_send(add_note(String::new()));
}
