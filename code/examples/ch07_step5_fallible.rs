// harness: run
//! Step 5: extraction can fail, and a handler may return anything that
//! converts into a reply. A failed extractor's reply becomes the reply of the
//! whole call, and the handler does not run.
//!
//! Run with: `cargo run --example ch07_step5_fallible`

use std::fmt;
use std::str::FromStr;

// ANCHOR: message
pub struct Message {
    pub user: String,
    pub text: String,
    /// How many arguments (words after the command) extractors have consumed.
    pub consumed: usize,
}
// ANCHOR_END: message

// ANCHOR: reply
/// What the bot answers.
#[derive(Debug, PartialEq)]
pub enum Reply {
    Say(String),
    Error(String),
    Nothing,
}

impl From<String> for Reply {
    fn from(text: String) -> Reply {
        Reply::Say(text)
    }
}

impl From<&str> for Reply {
    fn from(text: &str) -> Reply {
        Reply::Say(text.to_string())
    }
}

impl From<()> for Reply {
    fn from(_: ()) -> Reply {
        Reply::Nothing
    }
}
// ANCHOR_END: reply

impl fmt::Display for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reply::Say(text) => write!(f, "say: {text}"),
            Reply::Error(text) => write!(f, "error: {text}"),
            Reply::Nothing => write!(f, "(nothing)"),
        }
    }
}

// ANCHOR: trait
/// A value that can be built from a message, or a reply explaining why not.
pub trait FromMessage: Sized {
    fn from_message(msg: &mut Message) -> Result<Self, Reply>;
}
// ANCHOR_END: trait

pub struct User(pub String);

impl FromMessage for User {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        Ok(User(msg.user.clone()))
    }
}

// ANCHOR: arg
/// The next argument of the command, parsed: `Arg<u32>` reads a number.
pub struct Arg<T>(pub T);

impl<T: FromStr> FromMessage for Arg<T> {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        let position = msg.consumed + 1;
        let word = msg
            .text
            .split_whitespace()
            .nth(position)
            .ok_or_else(|| Reply::Error(format!("missing argument {position}")))?;
        let value = word.parse().map_err(|_| {
            Reply::Error(format!("cannot read {word:?} as argument {position}"))
        })?;
        msg.consumed += 1;
        Ok(Arg(value))
    }
}
// ANCHOR_END: arg

// ANCHOR: admin
/// A guard: it carries no data, and lets the handler run only for an admin.
pub struct Admin;

impl FromMessage for Admin {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        if msg.user == "ada" {
            Ok(Admin)
        } else {
            Err(Reply::Error("only admins can do that".to_string()))
        }
    }
}
// ANCHOR_END: admin

pub trait Handler<T> {
    fn call(&self, msg: &mut Message) -> Reply;
}

// ANCHOR: macro
macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, R, $($A),*> Handler<($($A,)*)> for F
        where
            F: Fn($($A),*) -> R,
            R: Into<Reply>,
            $($A: FromMessage,)*
        {
            fn call(&self, msg: &mut Message) -> Reply {
                $(
                    let $A = match $A::from_message(msg) {
                        Ok(value) => value,
                        Err(reply) => return reply,
                    };
                )*
                self($($A),*).into()
            }
        }
    };
}
// ANCHOR_END: macro

impl_handler!();
impl_handler!(A1);
impl_handler!(A1, A2);
impl_handler!(A1, A2, A3);
impl_handler!(A1, A2, A3, A4);
impl_handler!(A1, A2, A3, A4, A5);
impl_handler!(A1, A2, A3, A4, A5, A6);

fn dispatch<T, H: Handler<T>>(handler: H, msg: &mut Message) -> Reply {
    handler.call(msg)
}

// ANCHOR: handlers
fn roll(Arg(count): Arg<u32>, Arg(sides): Arg<u32>) -> String {
    format!("{count}d{sides}: between {count} and {}", count * sides)
}

fn shutdown(_: Admin, User(name): User) -> &'static str {
    println!("  (shutting down, as {name} asked)");
    "bye"
}

fn quiet() {}
// ANCHOR_END: handlers

fn message(user: &str, text: &str) -> Message {
    Message {
        user: user.to_string(),
        text: text.to_string(),
        consumed: 0,
    }
}

fn main() {
    // ANCHOR: calls
    println!("{}", dispatch(roll, &mut message("bob", "!roll 2 6")));
    println!("{}", dispatch(roll, &mut message("bob", "!roll 2")));
    println!("{}", dispatch(roll, &mut message("bob", "!roll two 6")));
    println!("{}", dispatch(shutdown, &mut message("bob", "!shutdown")));
    println!("{}", dispatch(shutdown, &mut message("ada", "!shutdown")));
    println!("{}", dispatch(quiet, &mut message("ada", "!quiet")));
    // ANCHOR_END: calls
}
