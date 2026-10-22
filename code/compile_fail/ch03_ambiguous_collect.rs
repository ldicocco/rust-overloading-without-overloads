// harness: compile-fail E0283
//! `collect` with nothing to say which collection to build.

// ANCHOR: caller
pub fn caller() {
    let words = "the quick brown fox".split(' ').collect();
    println!("{words:?}");
}
// ANCHOR_END: caller
