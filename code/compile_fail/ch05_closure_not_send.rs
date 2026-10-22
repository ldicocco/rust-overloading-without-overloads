// harness: compile-fail E0277
//! A closure that captures an `Rc` is not `Send`, because `Rc` is not.
use std::rc::Rc;

fn assert_send<T: Send>(_: &T) {}

// ANCHOR: caller
pub fn caller() {
    let shared = Rc::new(5);
    let uses_rc = move || *shared + 1;
    assert_send(&uses_rc);
}
// ANCHOR_END: caller
