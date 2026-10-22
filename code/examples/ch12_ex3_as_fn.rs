// harness: run
//! Exercise 3: turn one clause of an overload set into a closure.
//!
//! Run with: `cargo run --example ch12_ex3_as_fn`

use overload_lab::{Overload, overload};

overload! {
    pub fn describe {
        (n: i32) -> String { format!("int {n}") }
        (s: &str) -> String { format!("str {s:?}") }
    }
}

// ANCHOR: solution
/// The clause of `set` for one argument of type `A`, as a closure.
fn as_fn<S, A>(set: S) -> impl Fn(A) -> S::Output
where
    S: Overload<(A,)>,
{
    move |a| set.call((a,))
}

fn main() {
    println!("{:?}", ["a", "b"].map(as_fn(describe)));
    println!("{:?}", [1, 2].map(as_fn(describe)));
}
// ANCHOR_END: solution
