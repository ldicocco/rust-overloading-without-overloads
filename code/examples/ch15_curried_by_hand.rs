// harness: run
//! A function of three arguments, written as a function of one argument that
//! returns a function of one argument that returns a function of one argument.
//!
//! Run with: `cargo run --example ch15_curried_by_hand`

fn main() {
    // ANCHOR: by_hand
    // The usual way: one closure, three arguments.
    let volume = |w: i64, h: i64, d: i64| w * h * d;

    // The curried way: each closure takes one argument and returns the next
    // closure. `move` copies the captured arguments into the inner closures.
    let curried = |w: i64| move |h: i64| move |d: i64| w * h * d;

    println!("volume(2, 3, 4)     = {}", volume(2, 3, 4));
    println!("curried(2)(3)(4)    = {}", curried(2)(3)(4));

    // Partial application comes for free: fix the first two arguments.
    let floor_of_six = curried(2)(3);
    println!("floor_of_six(10)    = {}", floor_of_six(10));
    // ANCHOR_END: by_hand
}
