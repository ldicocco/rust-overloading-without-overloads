// harness: compile-fail E0207
//! A handler trait without a parameter: the impl for one-argument functions
//! has a type parameter, `A`, that nothing in the impl's header determines.
pub struct Message {
    pub text: String,
}

pub trait FromMessage {
    fn from_message(msg: &Message) -> Self;
}

// ANCHOR: impl
pub trait Handler {
    fn call(&self, msg: &Message) -> String;
}

impl<F, A> Handler for F
where
    F: Fn(A) -> String,
    A: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg))
    }
}
// ANCHOR_END: impl
