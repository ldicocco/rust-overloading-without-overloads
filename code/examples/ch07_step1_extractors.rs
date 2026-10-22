// harness: run
//! Step 1: a context (a chat message) and extractors, values that can be built
//! from it. The handlers are ordinary functions; calling them is still manual.
//!
//! Run with: `cargo run --example ch07_step1_extractors`

// ANCHOR: context
/// A chat message, as the bot receives it.
pub struct Message {
    pub user: String,
    pub channel: String,
    pub text: String,
}

/// A value that can be built from a message.
pub trait FromMessage {
    fn from_message(msg: &Message) -> Self;
}
// ANCHOR_END: context

// ANCHOR: extractors
/// Who sent the message.
pub struct User(pub String);

/// Where it was sent.
pub struct Channel(pub String);

/// What it says.
pub struct Text(pub String);

impl FromMessage for User {
    fn from_message(msg: &Message) -> Self {
        User(msg.user.clone())
    }
}

impl FromMessage for Channel {
    fn from_message(msg: &Message) -> Self {
        Channel(msg.channel.clone())
    }
}

impl FromMessage for Text {
    fn from_message(msg: &Message) -> Self {
        Text(msg.text.clone())
    }
}
// ANCHOR_END: extractors

// ANCHOR: handlers
fn greet(User(name): User) -> String {
    format!("hello, {name}")
}

fn echo(Channel(channel): Channel, Text(text): Text) -> String {
    format!("[{channel}] {text}")
}
// ANCHOR_END: handlers

fn main() {
    let msg = Message {
        user: "ada".to_string(),
        channel: "general".to_string(),
        text: "!echo hi there".to_string(),
    };
    // ANCHOR: manual
    // For every parameter: build a value of its type from the message.
    println!("{}", greet(User::from_message(&msg)));
    println!(
        "{}",
        echo(Channel::from_message(&msg), Text::from_message(&msg))
    );
    // ANCHOR_END: manual
}
