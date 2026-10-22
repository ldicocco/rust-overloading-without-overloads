// harness: compile-fail E0275
//! Every argument of a curried handler is one more level of nested obligations.
//! With the recursion limit lowered to 16, thirteen arguments are too many.
// ANCHOR: limit
#![recursion_limit = "16"]
// ANCHOR_END: limit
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
    #[rustfmt::skip]
    exec(|Int(a)| move |Int(b)| move |Int(c)| move |Int(d)| move |Int(e)|
         move |Int(f)| move |Int(g)| move |Int(h)| move |Int(i)| move |Int(j)|
         move |Int(k)| move |Int(l)| move |Int(m)|
         a + b + c + d + e + f + g + h + i + j + k + l + m);
}
// ANCHOR_END: caller
