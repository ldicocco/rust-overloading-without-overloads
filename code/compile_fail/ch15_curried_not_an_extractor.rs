// harness: compile-fail E0277
//! The second step of a curried handler takes a `String`, which is not an
//! extractor.
use std::marker::PhantomData;

pub struct Ctx;
pub trait FromCtx: Sized {
    fn from_ctx(ctx: &mut Ctx) -> Self;
}
pub struct Int(pub i64);
impl FromCtx for Int {
    fn from_ctx(_: &mut Ctx) -> Int {
        Int(1)
    }
}

pub struct Done;
pub struct More<M>(PhantomData<M>);
pub trait Curried<M> {}
impl<R: Into<i64>> Curried<Done> for R {}
impl<F, A: FromCtx, G: Curried<M>, M> Curried<More<(A, M)>> for F where F: FnOnce(A) -> G
{}

fn exec<M, H: Curried<M>>(_handler: H) {}

// ANCHOR: caller
pub fn caller() {
    exec(|Int(a)| move |s: String| a + s.len() as i64);
}
// ANCHOR_END: caller
