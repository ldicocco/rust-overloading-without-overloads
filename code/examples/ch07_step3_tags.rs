// harness: run
//! Step 3, fixed: every tag is a tuple, `(A,)` for one argument and `(A, B)`
//! for two. Tuples of different lengths never unify, so the impls stay apart
//! even though a tuple of extractors is now an extractor too.
//!
//! Run with: `cargo run --example ch07_step3_tags`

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

/// Two extractors side by side are an extractor.
impl<A: FromMessage, B: FromMessage> FromMessage for (A, B) {
    fn from_message(msg: &Message) -> Self {
        (A::from_message(msg), B::from_message(msg))
    }
}

pub trait Handler<T> {
    fn call(&self, msg: &Message) -> String;
}

// ANCHOR: impls
impl<F, A> Handler<(A,)> for F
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

// ANCHOR: handlers
fn quote(User(name): User, Text(text): Text) -> String {
    format!("{name} said: {text}")
}

/// One argument, which happens to be a pair.
fn quote_pair((User(name), Text(text)): (User, Text)) -> String {
    format!("{name} said: {text}")
}
// ANCHOR_END: handlers

fn main() {
    let msg = Message {
        user: "ada".to_string(),
        text: "hi there".to_string(),
    };
    println!("{}", dispatch(quote, &msg));
    println!("{}", dispatch(quote_pair, &msg));
}
