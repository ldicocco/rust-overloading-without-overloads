// harness: compile-fail E0277 extern=overload_lab
//! A handler with one argument that is not an extractor.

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
fn scaled(N(n): N, factor: u32) -> String {
    (n * i64::from(factor)).to_string()
}

pub fn caller() -> String {
    run(scaled, 21)
}
// ANCHOR_END: caller
