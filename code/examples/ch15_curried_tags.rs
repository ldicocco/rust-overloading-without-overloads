// harness: run
//! The tag of a curried handler records every step the compiler took to prove
//! that it is a handler.
//!
//! Run with: `cargo run --example ch15_curried_tags`

use std::any::type_name;
use std::marker::PhantomData;

pub struct Ctx {
    args: Vec<i64>,
    next: usize,
}

pub trait FromCtx: Sized {
    fn from_ctx(ctx: &mut Ctx) -> Self;
}

pub struct Int(pub i64);

impl FromCtx for Int {
    fn from_ctx(ctx: &mut Ctx) -> Int {
        let value = ctx.args[ctx.next];
        ctx.next += 1;
        Int(value)
    }
}

pub struct Remaining(pub i64);

impl FromCtx for Remaining {
    fn from_ctx(ctx: &mut Ctx) -> Remaining {
        let left = ctx.args.len() - ctx.next;
        Remaining(i64::try_from(left).expect("fewer than i64::MAX numbers"))
    }
}

pub struct Done;
pub struct More<M>(PhantomData<M>);

pub trait Curried<M> {
    fn run(self, ctx: &mut Ctx) -> i64;
}

impl<R: Into<i64>> Curried<Done> for R {
    fn run(self, _: &mut Ctx) -> i64 {
        self.into()
    }
}

impl<F, A, G, M> Curried<More<(A, M)>> for F
where
    F: FnOnce(A) -> G,
    A: FromCtx,
    G: Curried<M>,
{
    fn run(self, ctx: &mut Ctx) -> i64 {
        let a = A::from_ctx(ctx);
        self(a).run(ctx)
    }
}

// ANCHOR: tag_of
/// The tag the compiler inferred for `handler`, without the module path.
/// (`type_name` is meant for diagnostics; its exact format is not guaranteed.)
fn tag_of<M, H: Curried<M>>(_handler: &H) -> String {
    type_name::<M>().replace("ch15_curried_tags::", "")
}
// ANCHOR_END: tag_of

fn main() {
    // ANCHOR: tags
    println!("{}", tag_of(&41i32));
    println!("{}", tag_of(&|Int(a)| a * 2));
    println!("{}", tag_of(&|Int(a)| move |Remaining(r)| a + r));
    println!(
        "{}",
        tag_of(&|Int(a)| move |Int(b)| move |Int(c)| a * b + c)
    );
    // ANCHOR_END: tags
}
