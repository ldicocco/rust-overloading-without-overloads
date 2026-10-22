// harness: run
//! Exercise 1: an extractor for the first `@name` mentioned in a message.
//!
//! Run with: `cargo run --example ch07_ex1_mention`

#[path = "ch07_bot/mod.rs"]
mod bot;
use bot::{Bot, FromMessage, Message, Reply, User};

// ANCHOR: solution
/// The first word of the message that starts with `@`, without the `@`.
pub struct Mention(pub String);

impl FromMessage for Mention {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        msg.text
            .split_whitespace()
            .find_map(|word| word.strip_prefix('@'))
            .map(|name| Mention(name.to_string()))
            .ok_or_else(|| Reply::Error("mention someone with @name".to_string()))
    }
}

fn poke(User(from): User, Mention(to): Mention) -> String {
    format!("{from} pokes {to}")
}
// ANCHOR_END: solution

fn main() {
    let bot = Bot::default().command("poke", poke).build();
    for text in ["!poke @bob", "!poke bob", "!poke please @carol"] {
        println!("{text:<20} {}", bot("ada", text));
    }
}
