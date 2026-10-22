// harness: compile-fail E0277
//! Checking `Clone` on its own says which capture is the problem.

use std::sync::Mutex;

fn assert_clone<T: Clone>(_: &T) {}

// ANCHOR: check
pub fn check() {
    let log = Mutex::new(Vec::<String>::new());
    let handler = move |line: String| async move {
        log.lock().unwrap().push(line);
        "logged"
    };
    assert_clone(&handler);
}
// ANCHOR_END: check
