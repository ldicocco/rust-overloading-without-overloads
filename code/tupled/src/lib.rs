#![doc = include_str!("../README.md")]
// ANCHOR: attributes
#![no_std]
#![forbid(unsafe_code)]
#![cfg_attr(feature = "nightly", feature(fn_traits, unboxed_closures, tuple_trait))]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "alloc")]
extern crate alloc;
// ANCHOR_END: attributes

// ANCHOR: surface
mod endpoint;
mod function;
mod handler;
mod macros;
#[cfg(feature = "nightly")]
mod nightly;
#[cfg(doctest)]
mod rejected;
mod set;

pub use endpoint::{Bound, Endpoint, bind};
#[cfg(feature = "alloc")]
pub use endpoint::{BoxEndpoint, boxed};
pub use function::Function;
pub use handler::{Context, FromContext, Handler};
pub use set::{Overload, Set};
#[cfg(feature = "macros")]
pub use tupled_macros::overloads;
// ANCHOR_END: surface

// ANCHOR: private
/// What seals a trait: its hidden method returns a type that other crates
/// cannot name.
mod private {
    #[derive(Debug)]
    pub struct Seal;
}
// ANCHOR_END: private
