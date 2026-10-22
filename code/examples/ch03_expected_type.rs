// harness: run
//! Where the expected type comes from: an annotation, a parameter, a return
//! type, a field, a later use, or a turbofish.
//!
//! Run with: `cargo run --example ch03_expected_type`

use std::collections::BTreeSet;

struct Config {
    retries: u32,
}

fn square(x: f64) -> f64 {
    x * x
}

fn parse_port(s: &str) -> Option<u16> {
    s.parse().ok() // the return type says: u16
}

fn main() {
    // ANCHOR: sources
    // 1. A `let` annotation.
    let a: u64 = "7".parse().unwrap();

    // 2. A function parameter: `square` takes an f64.
    let b = square("1.5".parse().unwrap());

    // 3. A return type (inside `parse_port`).
    let c = parse_port("8080");

    // 4. A struct field.
    let config = Config {
        retries: "3".parse().unwrap(),
    };

    // 5. A later use: the first `insert` fixes the element type.
    let mut seen = BTreeSet::new();
    seen.insert('x');

    // 6. A turbofish on the method itself.
    let d = "0.25".parse::<f32>().unwrap();

    // 7. A partial annotation: `Vec<_>` fixes the collection, not the item.
    let e: Vec<_> = (1..=3).map(|i| i * 10).collect();

    println!("{a} {b} {c:?} {} {seen:?} {d} {e:?}", config.retries);
    // ANCHOR_END: sources
}
