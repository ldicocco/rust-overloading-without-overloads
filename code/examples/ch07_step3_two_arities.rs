// harness: run
//! Step 3, first try: a second impl for two-argument functions, with the tag
//! `(A, B)` next to the tag `A` of the one-argument impl. It compiles, but only
//! because no tuple implements `FromMessage`.
//!
//! Run with: `cargo run --example ch07_step3_two_arities`

pub struct Message {
    pub user: String,
    pub text: String,
}

pub trait FromMessage {
    fn from_message(msg: &Message) -> Self;
}

pub struct User(pub String);
pub struct Text(pub String);

impl FromMessage for User {
    fn from_message(msg: &Message) -> Self {
        User(msg.user.clone())
    }
}

impl FromMessage for Text {
    fn from_message(msg: &Message) -> Self {
        Text(msg.text.clone())
    }
}

pub trait Handler<T> {
    fn call(&self, msg: &Message) -> String;
}

// ANCHOR: impls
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
// ANCHOR_END: impls

fn dispatch<T, H: Handler<T>>(handler: H, msg: &Message) -> String {
    handler.call(msg)
}

fn greet(User(name): User) -> String {
    format!("hello, {name}")
}

fn quote(User(name): User, Text(text): Text) -> String {
    format!("{name} said: {text}")
}

fn main() {
    let msg = Message {
        user: "ada".to_string(),
        text: "hi there".to_string(),
    };
    println!("{}", dispatch(greet, &msg));
    println!("{}", dispatch(quote, &msg));
}
