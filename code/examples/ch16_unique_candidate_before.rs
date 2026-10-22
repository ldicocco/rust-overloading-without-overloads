// harness: run
//! Inference by unique candidate: the marker `M` is found because exactly one
//! impl of `FromBody<_>` applies to `Token`.
//!
//! Run with: `cargo run --example ch16_unique_candidate_before`

use std::any::type_name;

// ANCHOR: framework
pub enum ViaParts {}
pub enum ViaBody {}

pub trait FromParts {}
pub trait FromBody<M> {}

/// Every parts extractor can be used where a body extractor is expected.
impl<T: FromParts> FromBody<ViaParts> for T {}

pub trait Handler<T> {}
impl<F, M, A> Handler<(M, A)> for F
where
    F: Fn(A),
    A: FromBody<M>,
{
}

fn route<T, H: Handler<T>>(_: H) -> String {
    type_name::<T>().replace("ch16_unique_candidate_before::", "")
}
// ANCHOR_END: framework

// ANCHOR: token
pub struct Token;
impl FromParts for Token {}
// ANCHOR_END: token

fn main() {
    // ANCHOR: main
    println!("{}", route(|_: Token| {}));
    // ANCHOR_END: main
}
