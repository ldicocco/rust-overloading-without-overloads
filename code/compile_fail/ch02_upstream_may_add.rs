// harness: compile-fail E0119
//! A blanket impl over a foreign, non-fundamental trait next to an impl for a
//! foreign type: the standard library could one day make them overlap.

pub trait Needle {
    fn describe(&self) -> String;
}

// ANCHOR: impls
impl Needle for char {
    fn describe(&self) -> String {
        format!("the character {self:?}")
    }
}

/// Anything that can be viewed as a string: `&str`, `String`, `Box<str>`, ...
impl<T: AsRef<str>> Needle for T {
    fn describe(&self) -> String {
        format!("the string {:?}", self.as_ref())
    }
}
// ANCHOR_END: impls
