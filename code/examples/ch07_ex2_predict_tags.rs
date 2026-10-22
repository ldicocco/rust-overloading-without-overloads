// harness: run
//! Exercise 2: the tags of three handlers of the finished chat bot.
//!
//! Run with: `cargo run --example ch07_ex2_predict_tags`

#[path = "ch07_bot/mod.rs"]
mod bot;
use bot::{Arg, Data, Handler, Rest, User};
use std::any::type_name;

fn tag_of<T, H: Handler<T>>(_handler: &H) -> &'static str {
    type_name::<T>()
}

// ANCHOR: solution
fn remember(User(name): User, Rest(text): Rest, Data(n): Data<u32>) -> String {
    format!("{name} {text} {n}")
}

fn main() {
    println!(
        "{}",
        tag_of(&|User(u): User, Arg(n): Arg<u8>| format!("{u} {n}"))
    );
    println!("{}", tag_of(&remember));
    println!("{}", tag_of(&|| "hi"));
}
// ANCHOR_END: solution
