// harness: run
//! A type parameter on the trait, different in each impl, makes the impls
//! distinct: the tag.
//!
//! Run with: `cargo run --example ch06_tag_parameter`

// ANCHOR: trait
/// `T` is the tag: it appears in no method, only in the impl headers.
pub trait Handler<T> {
    fn call(self) -> String;
}

impl<F: Fn(u8) -> String> Handler<(u8,)> for F {
    fn call(self) -> String {
        self(1)
    }
}

impl<F: Fn(u8, u8) -> String> Handler<(u8, u8)> for F {
    fn call(self) -> String {
        self(1, 2)
    }
}
// ANCHOR_END: trait

// ANCHOR: run
/// Generic over the tag too; callers never write it.
fn run<T, H: Handler<T>>(handler: H) -> String {
    handler.call()
}
// ANCHOR_END: run

// ANCHOR: handlers
fn one(a: u8) -> String {
    format!("one argument: {a}")
}

fn two(a: u8, b: u8) -> String {
    format!("two arguments: {a} and {b}")
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: calls
    println!("{}", run(one));
    println!("{}", run(two));
    println!("{}", run(|a: u8| format!("a closure got {a}")));
    println!("{}", run(|a: u8, b: u8| format!("a closure got {}", a + b)));
    // ANCHOR_END: calls
}
