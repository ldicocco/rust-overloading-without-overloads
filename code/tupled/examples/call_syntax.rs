//! Real call syntax for overload sets, on a nightly compiler. Notice that this file
//! enables no unstable feature: the crate does.
//!
//! Run with: `cargo +nightly run --example call_syntax --features nightly`

use tupled::overload;

// ANCHOR: calls
overload! {
    fn area {
        (side: f64) -> f64 { side * side }
        (w: f64, h: f64) -> f64 { w * h }
        (name: &str) -> String { format!("the area of {name}") }
    }
}

fn main() {
    println!("{} {}", area(3.0), area(2.0, 5.0));
    println!("{}", area("a circle"));

    // A set is a function for the standard library too.
    let areas: Vec<f64> = [1.0, 2.0, 3.0].into_iter().map(area).collect();
    println!("{areas:?}");
}
// ANCHOR_END: calls
