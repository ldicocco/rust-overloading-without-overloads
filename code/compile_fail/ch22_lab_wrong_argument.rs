// harness: compile-fail E0277 extern=overload_lab
//! The framework of Chapter 14: the wrong argument is somewhere in the handler.
use overload_lab::extractor_framework;

pub struct Ctx;

extractor_framework! {
    context = Ctx; output = String; extractor = FromCtx; handler = CtxHandler;
}

struct Name(String);
impl FromCtx for Name {
    fn extract(_: &mut Ctx) -> Result<Self, String> {
        Ok(Name("ada".to_string()))
    }
}

// ANCHOR: handler
fn greet(Name(name): Name, times: u32) -> String {
    name.repeat(times as usize)
}

pub fn register<T>(_handler: impl CtxHandler<T>) {}

pub fn caller() {
    register(greet);
}
// ANCHOR_END: handler
