// harness: compile-fail E0207
//! The argument type `A` appears only in a bound: nothing in the impl header
//! fixes it, so the compiler cannot tell which `A` an impl is for.
pub trait Handler {
    fn call(self) -> String;
}

// ANCHOR: impl
impl<F, A> Handler for F
where
    F: Fn(A) -> String,
    A: Default,
{
    fn call(self) -> String {
        self(A::default())
    }
}
// ANCHOR_END: impl
