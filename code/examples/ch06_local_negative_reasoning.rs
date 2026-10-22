// harness: run
//! The same shape as `compile_fail/ch06_upstream_may_add.rs`, with a trait of
//! our own: no other crate can make a tuple implement `Component`, so the
//! blanket impl and the tuple impl cannot overlap.
//!
//! Run with: `cargo run --example ch06_local_negative_reasoning`

use std::any::type_name;

// ANCHOR: impls
/// A local trait: only this crate, or the crate that owns a type, can
/// implement it, and no crate owns tuples.
pub trait Component {}

pub trait Bundle {
    fn names(out: &mut Vec<&'static str>);
}

/// One component is a bundle.
impl<C: Component> Bundle for C {
    fn names(out: &mut Vec<&'static str>) {
        out.push(type_name::<C>());
    }
}

/// A pair of bundles is a bundle.
impl<A: Bundle, B: Bundle> Bundle for (A, B) {
    fn names(out: &mut Vec<&'static str>) {
        A::names(out);
        B::names(out);
    }
}
// ANCHOR_END: impls

struct Position;
struct Velocity;
struct Health;
impl Component for Position {}
impl Component for Velocity {}
impl Component for Health {}

fn names_of<B: Bundle>() -> Vec<&'static str> {
    let mut out = Vec::new();
    B::names(&mut out);
    out
}

fn main() {
    // ANCHOR: calls
    println!("{:?}", names_of::<Position>());
    println!("{:?}", names_of::<(Position, (Velocity, Health))>());
    // ANCHOR_END: calls
}
