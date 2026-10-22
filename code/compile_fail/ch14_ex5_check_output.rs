// harness: compile-fail E0277 extern=overload_lab
//! Exercise 5: a helper that asks only about the result of a handler.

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

// ANCHOR: solution
/// Compiles only if `f`, a one-argument function, returns something that
/// converts into the output.
fn assert_output<F, A, R>(_: &F)
where
    F: FnOnce(A) -> R,
    R: Into<String>,
{
}

fn double(N(n): N) -> i64 {
    2 * n
}

pub fn check() {
    assert_output(&double);
}
// ANCHOR_END: solution
