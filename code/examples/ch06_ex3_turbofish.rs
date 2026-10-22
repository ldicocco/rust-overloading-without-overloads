// harness: run
//! Exercise 3: when two impls fit, the caller names the tag.
//!
//! Run with: `cargo run --example ch06_ex3_turbofish`

pub trait Handler<T> {
    fn call(self) -> String;
}

fn run<T, H: Handler<T>>(handler: H) -> String {
    handler.call()
}

pub struct Both;

impl Handler<(u8,)> for Both {
    fn call(self) -> String {
        "one".to_string()
    }
}

impl Handler<(u8, u8)> for Both {
    fn call(self) -> String {
        "two".to_string()
    }
}

fn main() {
    // ANCHOR: solution
    println!("{}", run::<(u8,), _>(Both));
    println!("{}", run::<(u8, u8), _>(Both));
    // ANCHOR_END: solution
}
