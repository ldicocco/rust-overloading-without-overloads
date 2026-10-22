// harness: compile-fail E0283
//! Exercise 3.1: `sum` with nothing to say what kind of sum.

// ANCHOR: caller
pub fn caller() {
    let total = [1, 2, 3].iter().sum();
    println!("{total}");
}
// ANCHOR_END: caller
