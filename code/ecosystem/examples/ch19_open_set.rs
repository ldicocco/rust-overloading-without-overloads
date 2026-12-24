// harness: run
//! An overload set that another crate can extend. The set `area` is defined in
//! the library `ecosystem_examples`, with invoke 0.1.0; this example is a
//! different crate and adds a clause for a type of its own.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_open_set`

use ecosystem_examples::{Area, area};
use invoke::Invoke;

// ANCHOR: extend
struct Triangle {
    base: f64,
    height: f64,
}

/// Foreign trait, foreign tag, local type: the orphan rules accept it.
impl Invoke<Area> for Triangle {
    type Output = f64;
    fn invoke(self) -> f64 {
        self.base * self.height / 2.0
    }
}
// ANCHOR_END: extend

fn main() {
    // ANCHOR: calls
    println!("{}", area(3.0));
    println!("{}", area((2.0, 5.0)));
    println!(
        "{}",
        area(Triangle {
            base: 4.0,
            height: 3.0
        })
    );
    // ANCHOR_END: calls
}
