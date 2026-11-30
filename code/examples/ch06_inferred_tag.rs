// harness: run
//! Print the tag the compiler infers: it records the argument types of the
//! function, that is, which impl was used.
//!
//! Run with: `cargo run --example ch06_inferred_tag`

use std::any::type_name;

// ANCHOR: from_arg
/// Arguments are parsed from strings; a few types know how.
pub trait FromArg: Sized {
    fn from_arg(arg: &str) -> Option<Self>;
}

impl FromArg for u8 {
    fn from_arg(arg: &str) -> Option<u8> {
        arg.parse().ok()
    }
}

impl FromArg for bool {
    fn from_arg(arg: &str) -> Option<bool> {
        arg.parse().ok()
    }
}

impl FromArg for String {
    fn from_arg(arg: &str) -> Option<String> {
        Some(arg.to_string())
    }
}
// ANCHOR_END: from_arg

// ANCHOR: handler
pub trait Handler<T> {
    fn call(self, args: &[&str]) -> Option<String>;
}

impl<F, A> Handler<(A,)> for F
where
    F: Fn(A) -> String,
    A: FromArg,
{
    fn call(self, args: &[&str]) -> Option<String> {
        Some(self(A::from_arg(args.first()?)?))
    }
}

impl<F, A, B> Handler<(A, B)> for F
where
    F: Fn(A, B) -> String,
    A: FromArg,
    B: FromArg,
{
    fn call(self, args: &[&str]) -> Option<String> {
        Some(self(
            A::from_arg(args.first()?)?,
            B::from_arg(args.get(1)?)?,
        ))
    }
}

/// The tag inferred for `handler`, as a string.
fn tag_of<T, H: Handler<T>>(_: &H) -> &'static str {
    type_name::<T>()
}
// ANCHOR_END: handler

// ANCHOR: handlers
fn square(n: u8) -> String {
    let n = u32::from(n);
    (n * n).to_string()
}

fn greet(name: String, loud: bool) -> String {
    if loud {
        format!("HELLO, {}!", name.to_uppercase())
    } else {
        format!("hello, {name}")
    }
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: calls
    println!("square: tag {}", tag_of(&square));
    println!("greet:  tag {}", tag_of(&greet));
    println!("{:?}", square.call(&["12"]));
    println!("{:?}", greet.call(&["ada", "true"]));
    println!("{:?}", greet.call(&["ada", "maybe"]));
    // ANCHOR_END: calls
}
