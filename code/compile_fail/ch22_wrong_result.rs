// harness: compile-fail E0277 extern=tupled
//! The arguments are fine, and the result is not.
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
fn length(Name(name): Name) -> usize {
    name.len()
}

pub fn caller() {
    bind::<Ctx, _, _>(length);
}
// ANCHOR_END: handler
