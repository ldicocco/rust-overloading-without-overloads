// harness: compile-fail E0525 extern=tupled
//! A closure that changes what it captured is not `Fn`.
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
pub fn caller() {
    let mut calls = 0;
    bind::<Ctx, _, _>(move |Name(name): Name| {
        calls += 1;
        format!("{name} {calls}")
    });
}
// ANCHOR_END: handler
