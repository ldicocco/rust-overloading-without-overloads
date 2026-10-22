// harness: compile-fail E0119
//! Without a `Component` trait, "one component is a bundle" must be a blanket
//! impl over every type, and it overlaps the impl for tuples: a tuple is a type
//! too.
pub struct World;

pub trait Bundle {
    fn insert(self, world: &mut World);
}

// ANCHOR: impls
/// Any value is a bundle of one component...
impl<C: 'static> Bundle for C {
    fn insert(self, _world: &mut World) {}
}

/// ...and a pair of bundles is a bundle.
impl<A: Bundle, B: Bundle> Bundle for (A, B) {
    fn insert(self, world: &mut World) {
        self.0.insert(world);
        self.1.insert(world);
    }
}
// ANCHOR_END: impls
