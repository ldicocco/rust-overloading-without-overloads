// harness: compile-fail E0277
//! The standard library implements `Debug` for tuples of up to twelve elements.

// ANCHOR: caller
pub fn caller() -> String {
    let twelve = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
    let thirteen = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13);
    format!("{twelve:?} {thirteen:?}")
}
// ANCHOR_END: caller
