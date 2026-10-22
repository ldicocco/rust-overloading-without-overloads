// harness: run
//! One impl per arity, written by hand: correct, and tedious.
//!
//! Run with: `cargo run --example ch13_by_hand`

use std::fmt::Debug;

// ANCHOR: trait
/// Describe every element of a tuple.
trait Describe {
    fn describe(&self) -> Vec<String>;
}
// ANCHOR_END: trait

// ANCHOR: impls
impl Describe for () {
    fn describe(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<A: Debug> Describe for (A,) {
    fn describe(&self) -> Vec<String> {
        vec![format!("{:?}", self.0)]
    }
}

impl<A: Debug, B: Debug> Describe for (A, B) {
    fn describe(&self) -> Vec<String> {
        vec![format!("{:?}", self.0), format!("{:?}", self.1)]
    }
}

impl<A: Debug, B: Debug, C: Debug> Describe for (A, B, C) {
    fn describe(&self) -> Vec<String> {
        vec![
            format!("{:?}", self.0),
            format!("{:?}", self.1),
            format!("{:?}", self.2),
        ]
    }
}
// ANCHOR_END: impls

fn main() {
    println!("{:?}", ().describe());
    println!("{:?}", (1,).describe());
    println!("{:?}", ("two", 2.0).describe());
    println!("{:?}", ('3', [3], Some(3)).describe());
}
