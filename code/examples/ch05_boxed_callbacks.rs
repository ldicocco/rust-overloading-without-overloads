// harness: run
//! Erasure, first look: a `Box<dyn Fn(..)>` holds any function or closure with
//! that signature, so callbacks of different types can share a `Vec`.
//!
//! Run with: `cargo run --example ch05_boxed_callbacks`

// ANCHOR: callbacks
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let suffix = String::from("!");
    let callbacks: Vec<Box<dyn Fn(&str) -> String>> = vec![
        Box::new(shout),
        Box::new(|s| s.chars().rev().collect()),
        Box::new(move |s| format!("{s}{suffix}")),
    ];
    for callback in &callbacks {
        println!("{}", callback("hello"));
    }
}
// ANCHOR_END: callbacks
