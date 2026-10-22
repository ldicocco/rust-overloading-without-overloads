// harness: compile-fail E0277
//! Exercise 18.3: a message on the extractor trait, for the checks that name
//! one argument at a time.

pub struct Ctx;

// ANCHOR: solution
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an extractor",
    label = "this type cannot be built from a `Ctx`",
    note = "implement `Extract` for it, or wrap it in a type that does"
)]
pub trait Extract: Sized {
    fn extract(ctx: &Ctx) -> Self;
}
// ANCHOR_END: solution

fn assert_extract<T: Extract>() {}

pub fn check() {
    assert_extract::<u32>();
}
