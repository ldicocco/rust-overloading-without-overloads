// harness: run
//! The tags the compiler infers for handlers of different shapes, printed with
//! `std::any::type_name`.
//!
//! Run with: `cargo run --example ch07_inferred_tags`

use std::any::type_name;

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

impl<A: FromMessage, B: FromMessage> FromMessage for (A, B) {
    fn from_message(msg: &Message) -> Self {
        (A::from_message(msg), B::from_message(msg))
    }
}

pub trait Handler<T> {
    fn call(&self, msg: &Message) -> String;
}

macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, $($A),*> Handler<($($A,)*)> for F
        where
            F: Fn($($A),*) -> String,
            $($A: FromMessage,)*
        {
            fn call(&self, msg: &Message) -> String {
                $(let $A = $A::from_message(msg);)*
                self($($A),*)
            }
        }
    };
}

impl_handler!();
impl_handler!(A1);
impl_handler!(A1, A2);
impl_handler!(A1, A2, A3);

// ANCHOR: tag_of
/// The tag the compiler infers when `handler` is used as a `Handler<T>`.
fn tag_of<T, H: Handler<T>>(_handler: &H) -> &'static str {
    type_name::<T>()
}
// ANCHOR_END: tag_of

fn ping() -> String {
    "pong".to_string()
}

fn greet(User(name): User) -> String {
    format!("hello, {name}")
}

fn quote(User(name): User, Text(text): Text) -> String {
    format!("{name} said: {text}")
}

fn quote_pair((User(name), Text(text)): (User, Text)) -> String {
    format!("{name} said: {text}")
}

fn main() {
    // ANCHOR: print
    println!("ping        {}", tag_of(&ping));
    println!("greet       {}", tag_of(&greet));
    println!("quote       {}", tag_of(&quote));
    println!("quote_pair  {}", tag_of(&quote_pair));
    println!(
        "closure     {}",
        tag_of(&|Text(t): Text, User(u): User| t + &u)
    );
    // ANCHOR_END: print
    let msg = Message {
        user: "ada".to_string(),
        text: "hi".to_string(),
    };
    assert_eq!(
        Handler::call(&quote, &msg),
        Handler::call(&quote_pair, &msg)
    );
}
