// harness: compile-fail E0373
//! Without `move`, the inner closure borrows `w`, a parameter of the outer
//! closure that is gone by the time the inner closure runs.

// ANCHOR: missing_move
pub fn caller() -> i64 {
    let curried = |w: i64| |h: i64| w * h;
    curried(2)(3)
}
// ANCHOR_END: missing_move
