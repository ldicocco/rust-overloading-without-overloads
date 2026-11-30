// harness: run
//! Exercise 15.1: curried handlers whose extractors can fail. The first failure
//! ends the call, and the rest of the chain never runs.
//!
//! Run with: `cargo run --example ch15_ex1_fallible_curried`

use std::marker::PhantomData;

pub struct Ctx {
    args: Vec<i64>,
    next: usize,
}

// ANCHOR: solution
pub trait FromCtx: Sized {
    fn from_ctx(ctx: &mut Ctx) -> Result<Self, String>;
}

pub struct Int(pub i64);

impl FromCtx for Int {
    fn from_ctx(ctx: &mut Ctx) -> Result<Int, String> {
        let value = *ctx
            .args
            .get(ctx.next)
            .ok_or_else(|| format!("missing argument #{}", ctx.next + 1))?;
        ctx.next += 1;
        Ok(Int(value))
    }
}

/// Accepts only positive numbers.
pub struct Positive(pub i64);

impl FromCtx for Positive {
    fn from_ctx(ctx: &mut Ctx) -> Result<Positive, String> {
        let Int(value) = Int::from_ctx(ctx)?;
        if value > 0 {
            Ok(Positive(value))
        } else {
            Err(format!("{value} is not positive"))
        }
    }
}

pub struct Done;
pub struct More<M>(PhantomData<M>);

pub trait Curried<M> {
    fn run(self, ctx: &mut Ctx) -> Result<i64, String>;
}

impl<R: Into<i64>> Curried<Done> for R {
    fn run(self, _: &mut Ctx) -> Result<i64, String> {
        Ok(self.into())
    }
}

impl<F, A, G, M> Curried<More<(A, M)>> for F
where
    F: FnOnce(A) -> G,
    A: FromCtx,
    G: Curried<M>,
{
    fn run(self, ctx: &mut Ctx) -> Result<i64, String> {
        let a = A::from_ctx(ctx)?; // the first failure ends the call
        self(a).run(ctx)
    }
}
// ANCHOR_END: solution

fn exec<M, H: Curried<M>>(handler: H, args: &[i64]) -> Result<i64, String> {
    handler.run(&mut Ctx {
        args: args.to_vec(),
        next: 0,
    })
}

fn main() {
    let ratio = |Int(a)| move |Positive(b)| a / b;
    println!("{:?}", exec(ratio, &[10, 2]));
    println!("{:?}", exec(ratio, &[10, 0]));
    println!("{:?}", exec(ratio, &[10]));
}
