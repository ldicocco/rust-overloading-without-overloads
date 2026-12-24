//! A chat bot: commands are functions of any signature, in a map.
//!
//! Run with: `cargo run --example bot`

use std::collections::{BTreeMap, VecDeque};
use std::str::FromStr;

use tupled::{BoxEndpoint, Context, Endpoint, FromContext, boxed};

// ANCHOR: context
/// What a command is called with.
struct Message {
    user: String,
    /// The words that no extractor has taken yet.
    words: VecDeque<String>,
}

/// What a command answers.
struct Reply(String);

impl Context for Message {
    type Output = Reply;
}

impl<T: ToString> From<T> for Reply {
    fn from(value: T) -> Self {
        Self(value.to_string())
    }
}
// ANCHOR_END: context

// ANCHOR: extractors
struct User(String);

impl FromContext<Message> for User {
    fn from_context(message: &mut Message) -> Result<Self, Reply> {
        Ok(User(message.user.clone()))
    }
}

/// The next word, parsed.
struct Arg<T>(T);

impl<T: FromStr> FromContext<Message> for Arg<T> {
    fn from_context(message: &mut Message) -> Result<Self, Reply> {
        let word = message.words.pop_front().ok_or("an argument is missing")?;
        let value = word.parse().map_err(|_| format!("bad argument: {word}"))?;
        Ok(Arg(value))
    }
}
// ANCHOR_END: extractors

// ANCHOR: commands
fn hello(User(user): User) -> String {
    format!("hello, {user}")
}

fn add(Arg(a): Arg<i64>, Arg(b): Arg<i64>) -> i64 {
    a + b
}

/// Without an argument, one die has six sides.
fn roll(sides: Result<Arg<u32>, Reply>) -> String {
    let sides = sides.map_or(6, |Arg(sides)| sides);
    format!("rolling a die with {sides} sides")
}
// ANCHOR_END: commands

fn main() {
    // ANCHOR: main
    let version = env!("CARGO_PKG_VERSION").to_string();
    let commands: BTreeMap<&str, BoxEndpoint<Message>> = BTreeMap::from([
        ("hello", boxed(hello)),
        ("add", boxed(add)),
        ("roll", boxed(roll)),
        ("version", boxed(move || version.clone())),
    ]);

    for line in [
        "hello", "add 2 3", "add 2", "add 2 x", "roll", "roll 20", "version", "dance",
    ] {
        let mut message = Message {
            user: "ada".to_string(),
            words: line.split_whitespace().map(String::from).collect(),
        };
        let command = message.words.pop_front().unwrap_or_default();
        let Reply(reply) = match commands.get(command.as_str()) {
            Some(command) => command.call(&mut message),
            None => Reply::from("unknown command"),
        };
        println!("{line:<8} -> {reply}");
    }
    // ANCHOR_END: main
}
