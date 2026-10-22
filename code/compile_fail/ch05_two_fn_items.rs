// harness: compile-fail E0308
//! Two function items with the same signature still have different types.
fn double(x: i32) -> i32 {
    x * 2
}

fn triple(x: i32) -> i32 {
    x * 3
}

// ANCHOR: caller
pub fn caller() -> i32 {
    let mut op = double;
    op = triple;
    op(7)
}
// ANCHOR_END: caller
