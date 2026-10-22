// harness: compile-fail E0277
//! A closure that holds a mutable borrow is not `Clone`: two copies would be
//! two `&mut` to the same variable.
fn assert_clone<T: Clone>(_: &T) {}

// ANCHOR: caller
pub fn caller() {
    let mut total = 0;
    let add = || total += 1;
    assert_clone(&add);
}
// ANCHOR_END: caller
