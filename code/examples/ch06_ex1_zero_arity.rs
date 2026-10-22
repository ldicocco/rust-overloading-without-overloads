// harness: run
//! Exercise 1: a third impl, for functions of no arguments, with its own tag.
//!
//! Run with: `cargo run --example ch06_ex1_zero_arity`

pub trait Handler<T> {
    fn call(self) -> String;
}

// ANCHOR: solution
/// The empty tuple: the argument tuple of a function of no arguments.
impl<F: Fn() -> String> Handler<()> for F {
    fn call(self) -> String {
        self()
    }
}
// ANCHOR_END: solution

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

fn run<T, H: Handler<T>>(handler: H) -> String {
    handler.call()
}

fn zero() -> String {
    "no arguments".to_string()
}

fn main() {
    println!("{}", run(zero));
    println!("{}", run(|a: u8| format!("one argument: {a}")));
}
