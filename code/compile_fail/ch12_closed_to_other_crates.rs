// harness: compile-fail E0117 extern=overload_lab
//! Another crate cannot add a clause to an overload set, even for its own type:
//! a tuple is never a local type. `String` stands in for a set defined in some
//! other crate.

use overload_lab::Overload;

// ANCHOR: impls
pub struct Meters(pub f64);

// A set from another crate (`String` stands in for it: any foreign type).
impl Overload<(Meters,)> for String {
    type Output = f64;
    fn call(&self, (m,): (Meters,)) -> f64 {
        m.0
    }
}

// Without the tuple, the local type makes the impl legal.
impl Overload<Meters> for String {
    type Output = f64;
    fn call(&self, m: Meters) -> f64 {
        m.0
    }
}
// ANCHOR_END: impls
