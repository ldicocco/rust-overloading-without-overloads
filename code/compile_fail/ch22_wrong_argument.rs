// harness: compile-fail E0277 extern=tupled
//! The same mistake with `tupled`: the message names the argument.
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
fn greet(Name(name): Name, times: u32) -> String {
    name.repeat(times as usize)
}

pub fn caller() {
    bind::<Ctx, _, _>(greet);
}
// ANCHOR_END: handler
