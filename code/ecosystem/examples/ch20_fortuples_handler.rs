// harness: run
//! The handler impl of Chapter 7, one per arity, from a single template of
//! `fortuples!` (fortuples 0.9.1).
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_fortuples_handler`

use fortuples::fortuples;

// ANCHOR: traits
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
// ANCHOR_END: traits

// ANCHOR: template
fortuples! {
    #[tuples::max_size(8)]
    #[allow(unused_variables)]
    impl<F> Handler<#Tuple> for F
    where
        F: Fn(#(#Member),*) -> String,
        #(#Member: FromMessage),*
    {
        fn handle(&self, message: &Message) -> String {
            self(#(#Member::from_message(message)),*)
        }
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
    // ANCHOR: calls
    let message = Message {
        user: "ada".into(),
        text: "hello".into(),
    };
    println!("{}", run(|| "pong".to_string(), &message));
    println!("{}", run(|User(u): User| format!("hi {u}"), &message));
    let echo = |User(u): User, Text(t): Text| format!("{u}: {t}");
    println!("{}", run(echo, &message));
    // ANCHOR_END: calls
}
