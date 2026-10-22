// harness: run
//! Exercise 4: Bevy-style tags. The tag of an arity is a function-pointer type
//! built from the argument types. Different arities give different pointer
//! types, which never unify, even though tuples of extractors are extractors.
//!
//! Run with: `cargo run --example ch07_ex4_fn_pointer_tags`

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

// ANCHOR: solution
macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, $($A),*> Handler<fn($($A),*)> for F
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
// ANCHOR_END: solution

impl_handler!();
impl_handler!(A1);
impl_handler!(A1, A2);
impl_handler!(A1, A2, A3);

fn tag_of<T, H: Handler<T>>(_handler: &H) -> &'static str {
    type_name::<T>()
}

fn quote(User(u): User, Text(t): Text) -> String {
    format!("{u}: {t}")
}

fn quote_pair((User(u), Text(t)): (User, Text)) -> String {
    format!("{u}: {t}")
}

fn main() {
    let msg = Message {
        user: "ada".to_string(),
        text: "hi".to_string(),
    };
    println!("{}  {}", Handler::call(&quote, &msg), tag_of(&quote));
    println!(
        "{}  {}",
        Handler::call(&quote_pair, &msg),
        tag_of(&quote_pair)
    );
}
