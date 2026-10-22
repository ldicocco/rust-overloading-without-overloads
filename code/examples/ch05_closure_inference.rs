// harness: run
//! Where a closure's parameter types come from: the bound of the function it is
//! passed to, or its later use, or an annotation.
//!
//! Run with: `cargo run --example ch05_closure_inference`

// ANCHOR: apply
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

fn measure<F: Fn(&str) -> usize>(f: F) -> usize {
    f("overloading")
}
// ANCHOR_END: apply

fn main() {
    // ANCHOR: from_bound
    // `x: i32` comes from the bound `F: Fn(i32) -> i32`.
    println!("{}", apply(|x| x + 1, 41));
    // `s: &str`, for any lifetime, comes from `F: Fn(&str) -> usize`.
    println!("{}", measure(|s| s.len()));
    // ANCHOR_END: from_bound

    // ANCHOR: from_use
    // Not passed directly: `x` stays unknown until the closure is used.
    let add_one = |x| x + 1;
    println!("{}", apply(add_one, 1));
    // ANCHOR_END: from_use

    // ANCHOR: annotated
    // A method call needs the type at once: annotate the parameter.
    let len = |s: &str| s.len();
    println!("{}", measure(len));
    // ANCHOR_END: annotated
}
