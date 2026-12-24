// harness: compile-fail E0425 workspace=ecosystem extern=impl_trait_for_tuples
//! The tuple must be the type the trait is implemented for.
use impl_trait_for_tuples::impl_for_tuples;

pub trait Handler<Args> {
    fn handle(&self) -> String;
}

// ANCHOR: attempt
#[impl_for_tuples(1, 4)]
impl<F: Fn(Tuple) -> String> Handler<Tuple> for F {
    fn handle(&self) -> String {
        String::new()
    }
}
// ANCHOR_END: attempt
