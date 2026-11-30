// harness: run
//! Lifting the arity cap: a handler is a value, or a function of one extractor
//! that returns a handler. Two impls cover every arity.
//!
//! Run with: `cargo run --example ch15_curried`

use std::marker::PhantomData;

// ANCHOR: context
/// The context: a list of numbers, read from left to right.
pub struct Ctx {
    args: Vec<i64>,
    next: usize,
}

/// An extractor builds a value from the context.
pub trait FromCtx: Sized {
    fn from_ctx(ctx: &mut Ctx) -> Self;
}

/// The next number.
pub struct Int(pub i64);

impl FromCtx for Int {
    fn from_ctx(ctx: &mut Ctx) -> Int {
        let value = ctx.args[ctx.next];
        ctx.next += 1;
        Int(value)
    }
}

/// How many numbers are left: an extractor that only looks.
pub struct Remaining(pub i64);

impl FromCtx for Remaining {
    fn from_ctx(ctx: &mut Ctx) -> Remaining {
        let left = ctx.args.len() - ctx.next;
        Remaining(i64::try_from(left).expect("fewer than i64::MAX numbers"))
    }
}
// ANCHOR_END: context

// ANCHOR: tags
/// Tag of the base case: nothing left to extract.
pub struct Done;

/// Tag of one step: `A` was extracted, and `M` is the tag of what comes next.
pub struct More<M>(PhantomData<M>);
// ANCHOR_END: tags

// ANCHOR: trait
/// A curried handler: something that, given the context, produces a number.
pub trait Curried<M> {
    fn run(self, ctx: &mut Ctx) -> i64;
}
// ANCHOR_END: trait

// ANCHOR: base
/// Base case: a plain value is a handler that extracts nothing.
impl<R: Into<i64>> Curried<Done> for R {
    fn run(self, _: &mut Ctx) -> i64 {
        self.into()
    }
}
// ANCHOR_END: base

// ANCHOR: step
/// Step: a function of one extractor whose result is again a handler.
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
// ANCHOR_END: step

// ANCHOR: exec
fn exec<M, H: Curried<M>>(handler: H, args: &[i64]) -> i64 {
    handler.run(&mut Ctx {
        args: args.to_vec(),
        next: 0,
    })
}
// ANCHOR_END: exec

// ANCHOR: register
/// Erase a curried handler: after this, no type mentions `M` or `H`. The box is
/// `'static` because what the closure captures, `handler`, is.
fn register<M, H>(handler: H) -> Box<dyn Fn(&mut Ctx) -> i64>
where
    H: Curried<M> + Clone + 'static,
{
    Box::new(move |ctx| handler.clone().run(ctx))
}
// ANCHOR_END: register

fn main() {
    // ANCHOR: calls
    // Arity 0: a bare value.
    println!("{}", exec(41i32, &[]));
    // Arity 1.
    println!("{}", exec(|Int(a)| a * 2, &[21]));
    // Arity 3.
    println!(
        "{}",
        exec(|Int(a)| move |Int(b)| move |Int(c)| a * b + c, &[6, 7, 0])
    );
    // ANCHOR_END: calls

    // ANCHOR: nine
    // Arity 9: no macro, no impl for nine arguments.
    #[rustfmt::skip]
    let sum9 = |Int(a)| move |Int(b)| move |Int(c)| move |Int(d)| move |Int(e)|
               move |Int(f)| move |Int(g)| move |Int(h)| move |Int(i)|
               a + b + c + d + e + f + g + h + i;
    println!("{}", exec(sum9, &[1, 2, 3, 4, 5, 6, 7, 8, 9]));
    // ANCHOR_END: nine

    // ANCHOR: observe
    // An extractor that observes how far the others have got.
    let progress = |Int(first)| move |Remaining(left)| first * 100 + left;
    println!("{}", exec(progress, &[7, 1, 1, 1]));
    // ANCHOR_END: observe

    // ANCHOR: registry
    let registry = [
        ("answer", register(42i64)),
        ("double", register(|Int(a)| a * 2)),
        (
            "mul_add",
            register(|Int(a)| move |Int(b)| move |Int(c)| a * b + c),
        ),
    ];
    for (name, handler) in &registry {
        let mut ctx = Ctx {
            args: vec![3, 4, 5],
            next: 0,
        };
        println!("{name:<8} -> {}", handler(&mut ctx));
    }
    // ANCHOR_END: registry
}
