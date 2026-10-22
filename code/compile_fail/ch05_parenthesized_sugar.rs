// harness: compile-fail E0658
//! On stable Rust, the `Fn` traits must be written with the parenthesized
//! sugar; their real form, with a tuple of arguments, is unstable.
// ANCHOR: bound
pub fn call<F: Fn<(u8,), Output = u8>>(f: F) -> u8 {
    f(1)
}
// ANCHOR_END: bound
