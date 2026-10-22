// harness: compile-fail E0119
//! Exercise 2: two impls with the same tag overlap again: the tag must record
//! what distinguishes them.
pub trait Handler<T> {
    fn call(self) -> String;
}

// ANCHOR: impls
impl<F: Fn(u8) -> String> Handler<(u8,)> for F {
    fn call(self) -> String {
        self(1)
    }
}

impl<F: Fn(u16) -> String> Handler<(u8,)> for F {
    fn call(self) -> String {
        self(1)
    }
}
// ANCHOR_END: impls
