// harness: compile-fail E0599
//! Trait methods are found only when the trait is in scope. The tiers live in a
//! module and the caller forgot to import them.
mod tiers {
    use std::fmt::Debug;

    pub struct W<T>(pub T);

    pub trait ViaDebug {
        fn describe(&self) -> String;
    }
    impl<T: Debug> ViaDebug for &&W<T> {
        fn describe(&self) -> String {
            format!("{:?}", self.0)
        }
    }
}

// ANCHOR: caller
pub fn caller() -> String {
    (&&tiers::W(42)).describe()
}
// ANCHOR_END: caller
