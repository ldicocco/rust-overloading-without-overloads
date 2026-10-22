// harness: compile-fail E0277 extern=overload_lab
//! The arguments are fine, but the result does not convert into the output.

use overload_lab::extractor_framework;

pub struct Ctx {
    n: i64,
}

extractor_framework! {
    context   = Ctx;
    output    = String;
    extractor = FromCtx;
    handler   = CtxHandler;
}

pub struct N(i64);

impl FromCtx for N {
    fn extract(ctx: &mut Ctx) -> Result<Self, String> {
        Ok(N(ctx.n))
    }
}

pub fn run<T, H: CtxHandler<T>>(handler: H, n: i64) -> String {
    handler.call(&mut Ctx { n })
}

// ANCHOR: caller
fn double(N(n): N) -> i64 {
    2 * n
}

pub fn caller() -> String {
    run(double, 21)
}
// ANCHOR_END: caller
