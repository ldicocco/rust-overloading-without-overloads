// harness: run
//! Step 2: a handler trait for one-argument functions. The argument type
//! becomes a parameter of the trait, so that the impl can name it.
//!
//! Run with: `cargo run --example ch07_step2_one_arity`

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

// ANCHOR: handler
/// A function that the bot can call. `T` is the type of its argument.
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
// ANCHOR_END: handler

// ANCHOR: dispatch
/// Call any handler. The caller never says what `T` is.
fn dispatch<T, H: Handler<T>>(handler: H, msg: &Message) -> String {
    handler.call(msg)
}
// ANCHOR_END: dispatch

fn greet(User(name): User) -> String {
    format!("hello, {name}")
}

fn shout(Text(text): Text) -> String {
    text.to_uppercase()
}

fn main() {
    let msg = Message {
        user: "ada".to_string(),
        text: "hi there".to_string(),
    };
    // ANCHOR: calls
    println!("{}", dispatch(greet, &msg));
    println!("{}", dispatch(shout, &msg));
    println!("{}", dispatch(|Text(t): Text| t.len().to_string(), &msg));
    // ANCHOR_END: calls
}
