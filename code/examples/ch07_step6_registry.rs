// harness: run
//! Step 6: erasure. Handlers of different types are stored in one map as boxed
//! closures, keyed by command name. The handler trait now takes `self` by
//! value, so it accepts `FnOnce` closures, and requires `Clone`, so that every
//! call gets a fresh copy.
//!
//! Run with: `cargo run --example ch07_step6_registry`

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

pub struct Message {
    pub user: String,
    pub text: String,
    /// How many arguments (words after the command) extractors have consumed.
    pub consumed: usize,
}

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

impl fmt::Display for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reply::Say(text) => write!(f, "say: {text}"),
            Reply::Error(text) => write!(f, "error: {text}"),
            Reply::Nothing => write!(f, "(nothing)"),
        }
    }
}

/// A value that can be built from a message, or a reply explaining why not.
pub trait FromMessage: Sized {
    fn from_message(msg: &mut Message) -> Result<Self, Reply>;
}

pub struct User(pub String);

impl FromMessage for User {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        Ok(User(msg.user.clone()))
    }
}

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

// ANCHOR: handler
/// A command handler. `T` is the tag; `Clone + 'static` let the bot store it.
pub trait Handler<T>: Clone + 'static {
    fn call(self, msg: &mut Message) -> Reply;
}

macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, R, $($A),*> Handler<($($A,)*)> for F
        where
            F: FnOnce($($A),*) -> R + Clone + 'static,
            R: Into<Reply>,
            $($A: FromMessage,)*
        {
            fn call(self, msg: &mut Message) -> Reply {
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
// ANCHOR_END: handler

impl_handler!();
impl_handler!(A1);
impl_handler!(A1, A2);
impl_handler!(A1, A2, A3);
impl_handler!(A1, A2, A3, A4);
impl_handler!(A1, A2, A3, A4, A5);
impl_handler!(A1, A2, A3, A4, A5, A6);

// ANCHOR: bot
/// A handler with its type and its tag erased.
type BoxedHandler = Box<dyn Fn(&mut Message) -> Reply>;

#[derive(Default)]
pub struct Bot {
    commands: BTreeMap<String, BoxedHandler>,
}

impl Bot {
    /// Register `handler` for `!name`. This is the last place where `T` and
    /// `H` are known; the boxed closure keeps the handler but not its tag.
    pub fn command<T, H: Handler<T>>(mut self, name: &str, handler: H) -> Bot {
        let erased: BoxedHandler = Box::new(move |msg| handler.clone().call(msg));
        self.commands.insert(name.to_string(), erased);
        self
    }

    /// Answer one message: find its command and run the handler.
    pub fn handle(&self, user: &str, text: &str) -> Reply {
        let Some(command) = text
            .split_whitespace()
            .next()
            .and_then(|w| w.strip_prefix('!'))
        else {
            return Reply::Nothing;
        };
        let mut msg = Message {
            user: user.to_string(),
            text: text.to_string(),
            consumed: 0,
        };
        match self.commands.get(command) {
            Some(handler) => handler(&mut msg),
            None => Reply::Error(format!("unknown command !{command}")),
        }
    }
}
// ANCHOR_END: bot

fn ping() -> &'static str {
    "pong"
}

fn roll(Arg(count): Arg<u32>, Arg(sides): Arg<u32>) -> String {
    format!("{count}d{sides}: between {count} and {}", count * sides)
}

fn shutdown(_: Admin) -> &'static str {
    "bye"
}

fn main() {
    // ANCHOR: register
    let motd = String::from("welcome to #general");
    let bot = Bot::default()
        .command("ping", ping)
        .command("roll", roll)
        .command("shutdown", shutdown)
        .command("motd", move || motd)
        .command("whoami", |User(name): User| format!("you are {name}"));
    // ANCHOR_END: register

    // ANCHOR: conversation
    let conversation = [
        ("bob", "!ping"),
        ("bob", "!roll 3 6"),
        ("bob", "!roll 3"),
        ("bob", "!motd"),
        ("bob", "!motd"),
        ("bob", "!whoami"),
        ("bob", "!shutdown"),
        ("bob", "!dance"),
        ("bob", "just chatting"),
    ];
    for (user, text) in conversation {
        println!("{user}> {text:<14} {}", bot.handle(user, text));
    }
    // ANCHOR_END: conversation
}
