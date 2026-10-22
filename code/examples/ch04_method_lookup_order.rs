// harness: run
//! Which impl does method lookup pick? Four probe types, each with impls of
//! `which` at a different set of reference levels, called through the same
//! receiver expression `&&&value`.
//!
//! Run with: `cargo run --example ch04_method_lookup_order`

use std::fmt::Display;

// ANCHOR: levels
// One trait per reference level, all with a method named `which`.
trait Level0 {
    fn which(&self) -> &'static str;
}
trait Level1 {
    fn which(&self) -> &'static str;
}
trait Level2 {
    fn which(&self) -> &'static str;
}
trait Level3 {
    fn which(&self) -> &'static str;
}

/// `level!(Level2 for &&A)` implements `Level2::which` for `&&A`; the method
/// returns the name of the type it is implemented for.
macro_rules! level {
    ($tr:ident for $ty:ty) => {
        impl $tr for $ty {
            fn which(&self) -> &'static str {
                stringify!($ty)
            }
        }
    };
}
// ANCHOR_END: levels

// ANCHOR: probes
struct A; // impls for A, &A, &&A and &&&A
level!(Level0 for A);
level!(Level1 for &A);
level!(Level2 for &&A);
level!(Level3 for &&&A);

struct B; // impls for B, &B and &&&B (no &&B)
level!(Level0 for B);
level!(Level1 for &B);
level!(Level3 for &&&B);

struct C; // impls for C and &C
level!(Level0 for C);
level!(Level1 for &C);

struct D; // an impl for D only
level!(Level0 for D);
// ANCHOR_END: probes

// ANCHOR: skipped
/// A wrapper whose impls have `where` clauses.
struct W<T>(T);

trait IfDisplay {
    fn pick(&self) -> String;
}
trait Otherwise {
    fn pick(&self) -> String;
}

// Applies only when `T: Display`; otherwise it is skipped, not an error.
impl<T: Display> IfDisplay for &W<T> {
    fn pick(&self) -> String {
        format!("Display: {}", self.0)
    }
}
impl<T> Otherwise for W<T> {
    fn pick(&self) -> String {
        "no Display".to_string()
    }
}
// ANCHOR_END: skipped

fn main() {
    // ANCHOR: calls
    println!("&&&A -> impl for {}", (&&&A).which());
    println!("&&&B -> impl for {}", (&&&B).which());
    println!("&&&C -> impl for {}", (&&&C).which());
    println!("&&&D -> impl for {}", (&&&D).which());
    // ANCHOR_END: calls

    // ANCHOR: skipped_calls
    println!("&&W(42)      -> {}", (&&W(42)).pick());
    println!("&&W(vec![1]) -> {}", (&&W(vec![1])).pick());
    // ANCHOR_END: skipped_calls

    // ANCHOR: one_ref
    // With one `&` fewer, `Otherwise` is found first, at the by-value step.
    println!("&W(42)       -> {}", (&W(42)).pick());
    // ANCHOR_END: one_ref
}
