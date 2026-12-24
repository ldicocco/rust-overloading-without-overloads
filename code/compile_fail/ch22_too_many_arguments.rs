// harness: compile-fail E0277 extern=tupled
//! Seventeen arguments: one more than the largest impl.
use tupled::{Context, FromContext, bind};

struct Ctx;
impl Context for Ctx {
    type Output = String;
}

struct Name(String);
impl FromContext<Ctx> for Name {
    fn from_context(_: &mut Ctx) -> Result<Self, String> {
        Ok(Name("ada".to_string()))
    }
}

// ANCHOR: handler
#[rustfmt::skip]
fn seventeen(
    _: Name, _: Name, _: Name, _: Name, _: Name, _: Name, _: Name, _: Name, _: Name,
    _: Name, _: Name, _: Name, _: Name, _: Name, _: Name, _: Name, _: Name,
) -> String {
    String::new()
}

pub fn caller() {
    bind::<Ctx, _, _>(seventeen);
}
// ANCHOR_END: handler
