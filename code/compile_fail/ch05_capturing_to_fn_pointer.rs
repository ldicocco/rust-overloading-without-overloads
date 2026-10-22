// harness: compile-fail E0308
//! Only closures that capture nothing coerce to function pointers.
// ANCHOR: caller
pub fn caller() -> i32 {
    let factor = 3;
    let scale: fn(i32) -> i32 = |x| x * factor;
    scale(7)
}
// ANCHOR_END: caller
