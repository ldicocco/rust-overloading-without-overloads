// harness: compile-fail E0283
//! The same program as `ch16_unique_candidate_before`, plus one impl added
//! somewhere else. The call did not change, and it no longer compiles.
use std::any::type_name;

pub enum ViaParts {}
pub enum ViaBody {}

pub trait FromParts {}
pub trait FromBody<M> {}

impl<T: FromParts> FromBody<ViaParts> for T {}

pub trait Handler<T> {}
impl<F, M, A> Handler<(M, A)> for F
where
    F: Fn(A),
    A: FromBody<M>,
{
}

fn route<T, H: Handler<T>>(_: H) -> &'static str {
    type_name::<T>()
}

pub struct Token;
impl FromParts for Token {}

// ANCHOR: new_impl
// Added later, in another module: `Token` can now also be read from the body.
impl FromBody<ViaBody> for Token {}
// ANCHOR_END: new_impl

// ANCHOR: caller
pub fn caller() -> &'static str {
    route(|_: Token| {})
}
// ANCHOR_END: caller
