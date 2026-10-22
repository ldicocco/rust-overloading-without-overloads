// harness: run
//! `FnOnce`, `FnMut` and `Fn`: what a closure does with its captures decides
//! which of the three traits it implements.
//!
//! Run with: `cargo run --example ch05_fn_traits`

// ANCHOR: callers
/// Calls `f` once: accepts every closure.
fn call_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

/// Calls `f` twice, and `f` may change its captures.
fn call_mut_twice<F: FnMut() -> String>(mut f: F) -> String {
    f();
    f()
}

/// Calls `f` twice through a shared reference.
fn call_twice<F: Fn() -> String>(f: F) -> String {
    f() + " " + &f()
}
// ANCHOR_END: callers

fn main() {
    // ANCHOR: closures
    let greeting = String::from("hello");
    // Moves `greeting` out of its capture: can run only once.
    let consume = move || greeting;

    let mut count = 0;
    // Changes its capture: can run many times, but needs `&mut`.
    let mut counter = || {
        count += 1;
        format!("count = {count}")
    };

    let name = String::from("world");
    // Only reads its capture.
    let read = || format!("name = {name}");
    // ANCHOR_END: closures

    // ANCHOR: calls
    println!("{}", call_once(consume));
    println!("{}", call_mut_twice(&mut counter));
    println!("{}", call_twice(&read));
    // A `Fn` closure is also `FnMut` and `FnOnce`:
    println!("{}", call_mut_twice(&read));
    println!("{}", call_once(read));
    // ANCHOR_END: calls
}
