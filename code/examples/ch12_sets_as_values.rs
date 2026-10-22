// harness: run
//! An overload set is a value: it can be stored, copied and passed to generic
//! code, which may require any number of its clauses.
//!
//! Run with: `cargo run --example ch12_sets_as_values`

use overload_lab::{Overload, ov, overload};

overload! {
    pub fn describe {
        (n: i32) -> String { format!("int {n}") }
        (s: &str) -> String { format!("str {s:?}") }
        (b: bool) -> String { format!("bool {b}") }
    }
}

overload! {
    pub fn shout {
        (n: i32) -> String { format!("INT {n}!") }
        (s: &str) -> String { format!("STR {}!", s.to_uppercase()) }
    }
}

// ANCHOR: apply_twice
/// Any set with a clause for `(A,)` will do.
fn apply_twice<S, A>(set: S, a: A) -> [S::Output; 2]
where
    S: Overload<(A,)>,
    A: Copy,
{
    [set.call((a,)), set.call((a,))]
}
// ANCHOR_END: apply_twice

// ANCHOR: report
/// This function needs two clauses of whatever set it is given.
fn report<S>(set: S, n: i32, s: &str) -> String
where
    S: for<'a> Overload<(&'a str,), Output = String>
        + Overload<(i32,), Output = String>,
{
    format!("{} / {}", set.call((n,)), set.call((s,)))
}
// ANCHOR_END: report

fn main() {
    // ANCHOR: calls
    println!("{:?}", apply_twice(describe, true));
    println!("{}", report(describe, 1, "one"));
    println!("{}", report(shout, 2, "two"));

    // A set in a variable, and in a closure that `map` can call.
    let f = describe;
    let words: Vec<String> = ["a", "b"].into_iter().map(|w| ov!(f(w))).collect();
    println!("{words:?}");
    // ANCHOR_END: calls
}
