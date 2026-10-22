// harness: compile-fail E0277
//! `PhantomData<T>` makes the struct behave as if it owned a `T`: with a tag
//! that is not `Send`, the struct is not `Send` either.
use std::marker::PhantomData;
use std::rc::Rc;

pub struct OwnsTag<H, T> {
    pub handler: H,
    _tag: PhantomData<T>,
}

fn assert_send<T: Send>() {}

// ANCHOR: caller
pub fn caller() {
    assert_send::<OwnsTag<u8, Rc<String>>>();
}
// ANCHOR_END: caller
