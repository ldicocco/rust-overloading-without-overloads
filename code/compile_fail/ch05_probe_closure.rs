// harness: compile-fail E0277
//! The autoref trick of Chapter 4 does not work on a closure in the function
//! that creates it: when the method is looked up, the closure's captures are
//! not known yet, so the first tier is chosen and its bound fails later.
struct Probe<'a, T>(&'a T);

trait Yes {
    fn is_send(&self) -> bool {
        true
    }
}
impl<T: Send> Yes for &Probe<'_, T> {}

trait No {
    fn is_send(&self) -> bool {
        false
    }
}
impl<T> No for Probe<'_, T> {}

// ANCHOR: caller
pub fn caller() -> bool {
    let shared = std::rc::Rc::new(5);
    let uses_rc = move || *shared + 1;
    (&&Probe(&uses_rc)).is_send()
}
// ANCHOR_END: caller
