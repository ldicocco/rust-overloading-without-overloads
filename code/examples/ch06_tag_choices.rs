// harness: run
//! Three ways to choose a tag: the number of arguments, and the function-pointer
//! type built from the argument and return types (Bevy's choice). The tuple of
//! argument types is the third, used in the rest of the chapter.
//!
//! Run with: `cargo run --example ch06_tag_choices`

use std::any::type_name;

// ANCHOR: by_arity
/// The tag is a number: enough to keep apart impls of different arities.
pub trait ByArity<const N: usize> {
    fn call(self) -> String;
}

impl<F: Fn(u8) -> String> ByArity<1> for F {
    fn call(self) -> String {
        self(1)
    }
}

impl<F: Fn(u8, u8) -> String> ByArity<2> for F {
    fn call(self) -> String {
        self(1, 2)
    }
}

fn arity_of<const N: usize, H: ByArity<N>>(_: &H) -> usize {
    N
}
// ANCHOR_END: by_arity

// ANCHOR: by_pointer
/// The tag is a function-pointer type: it can mention every type parameter
/// of the impl, as a tuple can.
pub trait ByPointer<Marker> {
    fn describe(&self) -> String;
}

impl<F, A, R> ByPointer<fn(A) -> R> for F
where
    F: Fn(A) -> R,
{
    fn describe(&self) -> String {
        format!("one argument, tag {}", type_name::<fn(A) -> R>())
    }
}

impl<F, A, B, R> ByPointer<fn(A, B) -> R> for F
where
    F: Fn(A, B) -> R,
{
    fn describe(&self) -> String {
        format!("two arguments, tag {}", type_name::<fn(A, B) -> R>())
    }
}

fn describe<M, H: ByPointer<M>>(handler: &H) -> String {
    handler.describe()
}
// ANCHOR_END: by_pointer

fn one(a: u8) -> String {
    format!("one: {a}")
}

fn two(a: u8, b: u8) -> String {
    format!("two: {a} {b}")
}

fn area(width: f64, height: f64) -> f64 {
    width * height
}

fn main() {
    // ANCHOR: calls
    println!(
        "arity of one: {}, of two: {}",
        arity_of(&one),
        arity_of(&two)
    );
    println!("{} / {}", one.call(), two.call());
    println!("{}", describe(&str::len));
    println!("{}", describe(&area));
    // ANCHOR_END: calls
}
