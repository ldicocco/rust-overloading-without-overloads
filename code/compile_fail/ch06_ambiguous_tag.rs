// harness: compile-fail E0283
//! A type with two impls of `Handler`, one per tag: `run` cannot tell which one
//! the caller means.
pub trait Handler<T> {
    fn call(self) -> String;
}

fn run<T, H: Handler<T>>(handler: H) -> String {
    handler.call()
}

// ANCHOR: both
/// Implemented by hand, twice.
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

pub fn caller() -> String {
    run(Both)
}
// ANCHOR_END: both
