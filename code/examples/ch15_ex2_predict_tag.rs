// harness: run
//! Exercise 15.2: the tag of a curried handler that starts with `Remaining`.
//!
//! Run with: `cargo run --example ch15_ex2_predict_tag`

use std::any::type_name;
use std::marker::PhantomData;

pub struct Ctx;
pub trait FromCtx: Sized {
    fn from_ctx(ctx: &mut Ctx) -> Self;
}
pub struct Int(pub i64);
impl FromCtx for Int {
    fn from_ctx(_: &mut Ctx) -> Int {
        Int(0)
    }
}
pub struct Remaining(pub i64);
impl FromCtx for Remaining {
    fn from_ctx(_: &mut Ctx) -> Remaining {
        Remaining(0)
    }
}

pub struct Done;
pub struct More<M>(PhantomData<M>);
pub trait Curried<M> {}
impl<R: Into<i64>> Curried<Done> for R {}
impl<F, A, G, M> Curried<More<(A, M)>> for F
where
    F: FnOnce(A) -> G,
    A: FromCtx,
    G: Curried<M>,
{
}

fn tag_of<M, H: Curried<M>>(_: &H) -> String {
    type_name::<M>().replace("ch15_ex2_predict_tag::", "")
}

fn main() {
    // ANCHOR: solution
    let handler = |Remaining(r)| move |Int(a)| move |Int(b)| a + b + r;
    println!("{}", tag_of(&handler));
    // ANCHOR_END: solution
}
