// harness: compile-fail E0282
//! An empty vector whose element type nothing determines.

// ANCHOR: caller
pub fn caller() -> usize {
    let items = Vec::new();
    items.len()
}
// ANCHOR_END: caller
