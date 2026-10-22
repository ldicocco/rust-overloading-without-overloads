// harness: compile-fail "is followed by `:`, which is not allowed for `pat_param` fragments"
//! The first attempt at `debug_handler!`: a pattern fragment cannot be followed
//! by the `:` that introduces the type.

// ANCHOR: macro
macro_rules! argument_types {
    ($($arg:pat_param : $ty:ty),*) => {};
}
// ANCHOR_END: macro
