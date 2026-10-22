// harness: compile-fail E0119
//! One trait, two blanket impls over every `F`: the impls overlap, even though
//! no closure implements both `Fn(u8)` and `Fn(u8, u8)`.
// ANCHOR: impls
pub trait Handler {
    fn call(self) -> String;
}

impl<F: Fn(u8) -> String> Handler for F {
    fn call(self) -> String {
        self(1)
    }
}

impl<F: Fn(u8, u8) -> String> Handler for F {
    fn call(self) -> String {
        self(1, 2)
    }
}
// ANCHOR_END: impls
