// harness: run
//! Two helpers that turn "this handler is not a handler" into a precise
//! question: is *this* type an extractor? Is *this* function a handler?
//!
//! Run with: `cargo run --example ch14_assert_extractor`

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

// ANCHOR: helpers
/// Compiles only if `E` is an extractor of this framework.
fn assert_extractor<E: FromCtx>() {}

/// Compiles only if `h` is a handler; returns the inferred tag's name.
fn assert_handler<T, H: CtxHandler<T>>(_: &H) -> &'static str {
    std::any::type_name::<T>()
}
// ANCHOR_END: helpers

fn double(N(n): N) -> String {
    (2 * n).to_string()
}

fn main() {
    // ANCHOR: checks
    assert_extractor::<N>();
    println!("double: tag {}", assert_handler(&double));
    println!("closure: tag {}", assert_handler(&|_: N, _: N| "two"));
    // ANCHOR_END: checks
    println!("{}", double.call(&mut Ctx { n: 21 }));
}
