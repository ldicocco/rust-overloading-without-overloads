// harness: compile-fail "lifetime may not live long enough"
//! Exercise 4: with `PhantomData<fn(T)>` the struct is contravariant in `T`,
//! so a tag with a longer lifetime no longer converts to a shorter one.
use std::marker::PhantomData;

pub struct RecordsTag<H, T> {
    pub handler: H,
    _tag: PhantomData<fn(T)>,
}

// ANCHOR: shorten
pub fn shorten<'a>(r: RecordsTag<u8, &'static str>) -> RecordsTag<u8, &'a str> {
    r
}
// ANCHOR_END: shorten
