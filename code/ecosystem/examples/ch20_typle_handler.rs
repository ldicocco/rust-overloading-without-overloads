// harness: run
//! The same handler impl with `#[typle]` (typle 0.13.0), which writes it as if
//! Rust had a bound "T is a tuple".
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_typle_handler`

use typle::typle;

struct Message {
    user: String,
    text: String,
}

trait FromMessage {
    fn from_message(message: &Message) -> Self;
}
trait Handler<Args> {
    fn handle(&self, message: &Message) -> String;
}

// ANCHOR: template
#[typle(Tuple for 0..=8)]
#[allow(unused_variables)]
impl<F, Args> Handler<Args> for F
where
    Args: Tuple,
    Args<_>: FromMessage,
    F: Fn(typle!(i in .. => Args<{i}>)) -> String,
{
    fn handle(&self, message: &Message) -> String {
        self(typle!(i in .. => Args::<{i}>::from_message(message)))
    }
}
// ANCHOR_END: template

struct User(String);
struct Text(String);
impl FromMessage for User {
    fn from_message(message: &Message) -> Self {
        User(message.user.clone())
    }
}
impl FromMessage for Text {
    fn from_message(message: &Message) -> Self {
        Text(message.text.clone())
    }
}

fn run<Args, H: Handler<Args>>(handler: H, message: &Message) -> String {
    handler.handle(message)
}

fn main() {
    let message = Message {
        user: "ada".into(),
        text: "hello".into(),
    };
    println!("{}", run(|| "pong".to_string(), &message));
    println!("{}", run(|User(u): User| format!("hi {u}"), &message));
    let echo = |User(u): User, Text(t): Text| format!("{u}: {t}");
    println!("{}", run(echo, &message));
}
