// harness: compile-fail E0282
//! A method call on a closure parameter needs its type at that point; nothing
//! has said what `s` is yet.
fn measure<F: Fn(&str) -> usize>(f: F) -> usize {
    f("overloading")
}

// ANCHOR: caller
pub fn caller() -> usize {
    let len = |s| s.len();
    measure(len)
}
// ANCHOR_END: caller
