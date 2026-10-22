// harness: compile-fail E0119
//! Once a tuple of extractors is an extractor too, the tag `A` of the
//! one-argument impl can be the tuple `(A, B)`, and the two impls overlap.
pub struct Message {
    pub text: String,
}

pub trait FromMessage {
    fn from_message(msg: &Message) -> Self;
}

// ANCHOR: tuple_extractor
/// Two extractors side by side are an extractor.
impl<A: FromMessage, B: FromMessage> FromMessage for (A, B) {
    fn from_message(msg: &Message) -> Self {
        (A::from_message(msg), B::from_message(msg))
    }
}
// ANCHOR_END: tuple_extractor

pub trait Handler<T> {
    fn call(&self, msg: &Message) -> String;
}

impl<F, A> Handler<A> for F
where
    F: Fn(A) -> String,
    A: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg))
    }
}

impl<F, A, B> Handler<(A, B)> for F
where
    F: Fn(A, B) -> String,
    A: FromMessage,
    B: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg), B::from_message(msg))
    }
}
