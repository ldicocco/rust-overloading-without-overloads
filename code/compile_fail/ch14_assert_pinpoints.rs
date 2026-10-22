// harness: compile-fail E0277 extern=overload_lab
//! The same mistake, found by asking about one argument at a time.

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

// ANCHOR: checks
fn assert_extractor<E: FromCtx>() {}

pub fn check_scaled() {
    assert_extractor::<N>();
    assert_extractor::<u32>();
}
// ANCHOR_END: checks
