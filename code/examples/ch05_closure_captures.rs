// harness: run
//! A closure is `Clone`, `Copy`, `Send` or `'static` when its captures are.
//! Every assertion below compiles; the ones that would fail are in
//! `compile_fail/ch05_closure_not_send.rs` and `ch05_closure_not_clone.rs`.
//!
//! Run with: `cargo run --example ch05_closure_captures`

// ANCHOR: assertions
fn assert_clone<T: Clone>(_: &T) {}
fn assert_copy<T: Copy>(_: &T) {}
fn assert_send<T: Send>(_: &T) {}
fn assert_static<T: 'static>(_: &T) {}
// ANCHOR_END: assertions

fn main() {
    // ANCHOR: checks
    // Captures nothing: like a unit struct.
    let nothing = || 1;
    assert_copy(&nothing);
    assert_send(&nothing);
    assert_static(&nothing);

    // Moves an `i32` in: as `Copy` and `Send` as the `i32`.
    let number = 7;
    let copies_number = move || number + 1;
    assert_copy(&copies_number);

    // Moves a `String` in: `Clone` (String is), but not `Copy`.
    let text = String::from("hello");
    let owns_text = move || text.len();
    assert_clone(&owns_text);
    assert_send(&owns_text);
    assert_static(&owns_text);

    // Borrows a local: `Copy` (a shared reference is), but not `'static`.
    let local = String::from("local");
    let borrows_local = || local.len();
    assert_copy(&borrows_local);
    // ANCHOR_END: checks

    let total = nothing() + copies_number() + owns_text() as i32;
    println!("all assertions hold ({total}, {})", borrows_local());
}
