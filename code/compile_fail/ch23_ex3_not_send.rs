// harness: compile-fail E0277 extern=tupled
//! Exercise 3: a handler that captures an `Rc`.
use std::rc::Rc;
use tupled::{BoxEndpoint, Context, boxed};

pub struct Ctx;
impl Context for Ctx {
    type Output = usize;
}

// ANCHOR: code
pub fn caller() -> BoxEndpoint<Ctx> {
    let names = Rc::new(vec!["ada", "bob"]);
    boxed(move || names.len())
}
// ANCHOR_END: code
