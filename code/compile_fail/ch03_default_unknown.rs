// harness: compile-fail E0790
//! `Default::default()` with nothing to say which type's default.

// ANCHOR: caller
pub fn caller() {
    let value = Default::default();
    println!("{value:?}");
}
// ANCHOR_END: caller
