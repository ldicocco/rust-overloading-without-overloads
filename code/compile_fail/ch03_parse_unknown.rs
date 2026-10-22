// harness: compile-fail E0284
//! `parse` with nothing to say which type to parse.

// ANCHOR: caller
pub fn caller() {
    let n = "42".parse().unwrap();
    println!("{n}");
}
// ANCHOR_END: caller
