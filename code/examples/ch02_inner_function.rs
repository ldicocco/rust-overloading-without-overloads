// harness: run
//! The inner-function trick: a generic shell, compiled once per argument type,
//! around a non-generic body, compiled once.
//!
//! Run with: `cargo run --example ch02_inner_function`

use std::any::type_name;

// ANCHOR: word_count
fn word_count<S: AsRef<str>>(text: S) -> usize {
    // This line runs in a different copy of `word_count` for every type `S`.
    println!("  in word_count::<{}>", type_name::<S>());

    // The real work: one copy, whatever `S` is.
    fn inner(text: &str) -> usize {
        text.split_whitespace().count()
    }
    inner(text.as_ref())
}
// ANCHOR_END: word_count

fn main() {
    // ANCHOR: calls
    let owned = String::from("one two three");
    println!("{}", word_count("a b"));
    println!("{}", word_count(&owned));
    println!("{}", word_count(owned));
    // ANCHOR_END: calls
}
