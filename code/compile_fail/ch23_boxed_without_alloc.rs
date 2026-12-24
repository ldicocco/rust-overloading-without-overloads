// harness: compile-fail E0432 extern=tupled features=none
//! `boxed` needs the feature `alloc`.
use tupled::{Context, FromContext, boxed};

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

// ANCHOR: code
pub fn caller() {
    boxed::<Ctx, _, _>(|Name(name): Name| name);
}
// ANCHOR_END: code
