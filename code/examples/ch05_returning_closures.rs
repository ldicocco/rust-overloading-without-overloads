// harness: run
//! Functions that return functions: `impl Fn` in return position, generic
//! composition, and closures that return closures.
//!
//! Run with: `cargo run --example ch05_returning_closures`

use std::any::TypeId;

fn type_id_of<T: 'static>(_: &T) -> TypeId {
    TypeId::of::<T>()
}

// ANCHOR: adder
/// Returns a closure. The caller sees only "some type that implements
/// `Fn(i32) -> i32`"; there is still exactly one such type.
fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
// ANCHOR_END: adder

// ANCHOR: compose
/// Takes two functions of any types and returns a third.
fn compose<F, G, A, B, C>(f: F, g: G) -> impl Fn(A) -> C
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
    move |a| g(f(a))
}
// ANCHOR_END: compose

fn main() {
    // ANCHOR: calls
    let add_two = adder(2);
    let add_ten = adder(10);
    println!("{} {}", add_two(1), add_ten(1));
    println!(
        "same type: {}",
        type_id_of(&add_two) == type_id_of(&add_ten)
    );

    let doubled_length = compose(str::len, |n: usize| n * 2);
    println!("{}", doubled_length("overloading"));
    // ANCHOR_END: calls

    // ANCHOR: curried
    // A closure that returns a closure: one argument at a time.
    let add = |a: i32| move |b: i32| a + b;
    let add_five = add(5);
    println!("{} {}", add_five(1), add(1)(2));
    // ANCHOR_END: curried
}
