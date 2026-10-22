// harness: run
//! Storing a tag in a struct: `PhantomData<fn() -> T>` mentions `T` without
//! owning one, so the tag cannot change whether the struct is `Send`, `Sync`,
//! or how it relates to its subtypes.
//!
//! Run with: `cargo run --example ch06_phantom_markers`

use std::marker::PhantomData;
use std::mem::size_of;
use std::rc::Rc;

// ANCHOR: structs
/// Looks like it owns a `T`: `Send` only if `T` is.
pub struct OwnsTag<H, T> {
    pub handler: H,
    _tag: PhantomData<T>,
}

/// Mentions `T` as the output of a function pointer: always `Send` and `Sync`.
pub struct RecordsTag<H, T> {
    pub handler: H,
    _tag: PhantomData<fn() -> T>,
}

impl<H, T> RecordsTag<H, T> {
    pub fn new(handler: H) -> Self {
        RecordsTag {
            handler,
            _tag: PhantomData,
        }
    }
}
// ANCHOR_END: structs

// ANCHOR: markers
/// Marker types: they exist only to be used as tags. An enum with no variants
/// cannot even be constructed.
pub enum ViaParts {}
pub struct IsFunction;
// ANCHOR_END: markers

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

// ANCHOR: covariant
/// `RecordsTag` is covariant in `T`, like `fn() -> T`: a tag with a longer
/// lifetime can be used where a shorter one is expected.
fn shorten<'a>(r: RecordsTag<u8, &'static str>) -> RecordsTag<u8, &'a str> {
    r
}
// ANCHOR_END: covariant

fn main() {
    // ANCHOR: checks
    // `Rc` is neither `Send` nor `Sync`, and `ViaParts` has no values at all.
    assert_send::<RecordsTag<u8, Rc<String>>>();
    assert_sync::<RecordsTag<u8, Rc<String>>>();
    assert_send::<RecordsTag<u8, ViaParts>>();
    assert_send::<OwnsTag<u8, IsFunction>>();

    println!("size of u8:                       {}", size_of::<u8>());
    println!(
        "size of RecordsTag<u8, ViaParts>: {}",
        size_of::<RecordsTag<u8, ViaParts>>()
    );
    println!(
        "size of OwnsTag<u8, [u64; 100]>:  {}",
        size_of::<OwnsTag<u8, [u64; 100]>>()
    );
    // ANCHOR_END: checks

    let r = shorten(RecordsTag::new(7));
    println!("handler after shortening the tag's lifetime: {}", r.handler);
}
