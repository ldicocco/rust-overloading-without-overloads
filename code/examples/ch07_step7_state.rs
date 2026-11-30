// harness: run
//! Step 7: shared state. The bot keeps values that every handler may ask for,
//! looked up by type; the extractor `Data<T>` hands out a clone.
//!
//! Run with: `cargo run --example ch07_step7_state`

use std::any::{Any, TypeId, type_name};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::rc::Rc;
use std::str::FromStr;

// ANCHOR: message
pub struct Message {
    pub user: String,
    pub text: String,
    /// How many arguments (words after the command) extractors have consumed.
    pub consumed: usize,
    /// The values the bot shares with every handler.
    pub shared: Rc<Shared>,
}

/// Values of any type, one per type.
#[derive(Default)]
pub struct Shared {
    values: HashMap<TypeId, Box<dyn Any>>,
}

impl Shared {
    pub fn insert<T: 'static>(&mut self, value: T) {
        self.values.insert(TypeId::of::<T>(), Box::new(value));
    }

    pub fn get<T: 'static>(&self) -> Option<&T> {
        self.values.get(&TypeId::of::<T>())?.downcast_ref::<T>()
    }
}
// ANCHOR_END: message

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

// ANCHOR: data
/// A clone of the shared value of type `T`. Share an `Rc<RefCell<..>>` to let
/// handlers change it.
pub struct Data<T>(pub T);

impl<T: Clone + 'static> FromMessage for Data<T> {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        match msg.shared.get::<T>() {
            Some(value) => Ok(Data(value.clone())),
            None => Err(Reply::Error(format!("no shared {}", type_name::<T>()))),
        }
    }
}

/// Everything after the arguments consumed so far.
pub struct Rest(pub String);

impl FromMessage for Rest {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        let words: Vec<&str> =
            msg.text.split_whitespace().skip(msg.consumed + 1).collect();
        Ok(Rest(words.join(" ")))
    }
}
// ANCHOR_END: data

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

impl_handler!();
impl_handler!(A1);
impl_handler!(A1, A2);
impl_handler!(A1, A2, A3);
impl_handler!(A1, A2, A3, A4);
impl_handler!(A1, A2, A3, A4, A5);
impl_handler!(A1, A2, A3, A4, A5, A6);

type BoxedHandler = Box<dyn Fn(&mut Message) -> Reply>;

// ANCHOR: bot
#[derive(Default)]
pub struct Bot {
    commands: BTreeMap<String, BoxedHandler>,
    shared: Shared,
}
// ANCHOR_END: bot

impl Bot {
    // ANCHOR: share
    /// Share `value` with every handler (one value per type).
    pub fn share<T: 'static>(mut self, value: T) -> Bot {
        self.shared.insert(value);
        self
    }
    // ANCHOR_END: share

    pub fn command<T, H: Handler<T>>(mut self, name: &str, handler: H) -> Bot {
        let erased: BoxedHandler = Box::new(move |msg| handler.clone().call(msg));
        self.commands.insert(name.to_string(), erased);
        self
    }

    /// Freeze the shared values and return a function that answers messages.
    pub fn build(self) -> impl Fn(&str, &str) -> Reply {
        let shared = Rc::new(self.shared);
        let commands = self.commands;
        move |user: &str, text: &str| {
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
                shared: Rc::clone(&shared),
            };
            match commands.get(command) {
                Some(handler) => handler(&mut msg),
                None => Reply::Error(format!("unknown command !{command}")),
            }
        }
    }
}

// ANCHOR: handlers
/// The quotes the bot remembers, shared by `!remember` and `!quote`.
type Quotes = Rc<RefCell<Vec<String>>>;

fn remember(User(name): User, Rest(text): Rest, Data(quotes): Data<Quotes>) -> String {
    quotes.borrow_mut().push(format!("{text} ({name})"));
    format!("remembered quote #{}", quotes.borrow().len())
}

fn quote(Arg(n): Arg<usize>, Data(quotes): Data<Quotes>) -> String {
    let quotes = quotes.borrow();
    match n.checked_sub(1).and_then(|i| quotes.get(i)) {
        Some(q) => format!("#{n}: {q}"),
        None => format!("no quote #{n}"),
    }
}

fn prefix(Data(prefix): Data<&'static str>, Rest(text): Rest) -> String {
    format!("{prefix} {text}")
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: register
    let bot = Bot::default()
        .share(Quotes::default())
        .share("[bot]")
        .command("remember", remember)
        .command("quote", quote)
        .command("say", prefix)
        .command("count", |Data(n): Data<u64>| n.to_string())
        .build();
    // ANCHOR_END: register

    let conversation = [
        (
            "ada",
            "!remember premature optimization is the root of all evil",
        ),
        ("bob", "!remember talk is cheap"),
        ("bob", "!quote 2"),
        ("ada", "!quote 1"),
        ("ada", "!quote 3"),
        ("bob", "!say hello everyone"),
        ("bob", "!count"),
    ];
    for (user, text) in conversation {
        println!("{user}> {text}");
        println!("     {}", bot(user, text));
    }
}
