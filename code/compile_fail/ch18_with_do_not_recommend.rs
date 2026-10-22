// harness: compile-fail E0277
//! `#[diagnostic::do_not_recommend]` on the `Option` impl: the explanation
//! stops at `Option<u32>`, and that impl is no longer suggested.

pub struct Ctx;

pub trait Extract: Sized {
    fn extract(ctx: &Ctx) -> Self;
}

pub struct Method;

impl Extract for Method {
    fn extract(_: &Ctx) -> Self {
        Method
    }
}

// ANCHOR: impls
/// An optional extractor: `None` never happens in this tiny framework.
#[diagnostic::do_not_recommend]
impl<T: Extract> Extract for Option<T> {
    fn extract(ctx: &Ctx) -> Self {
        Some(T::extract(ctx))
    }
}

pub trait Handler<T> {
    fn call(self, ctx: &Ctx);
}

/// Only one arity.
impl<F, A: Extract> Handler<(A,)> for F
where
    F: FnOnce(A),
{
    fn call(self, ctx: &Ctx) {
        self(A::extract(ctx))
    }
}
// ANCHOR_END: impls

pub fn register<T, H: Handler<T>>(_: H) {}

// ANCHOR: caller
fn show(_: Option<u32>) {}

pub fn caller() {
    register(show);
}
// ANCHOR_END: caller
