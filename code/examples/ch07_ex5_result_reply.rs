// harness: run
//! Exercise 5: handlers that return `Result<T, String>`.
//!
//! Run with: `cargo run --example ch07_ex5_result_reply`

#[path = "ch07_bot/mod.rs"]
mod bot;
use bot::{Arg, Bot, Reply};

// ANCHOR: solution
/// `Ok` becomes whatever `T` becomes; `Err` becomes an error reply.
impl<T: Into<Reply>> From<Result<T, String>> for Reply {
    fn from(result: Result<T, String>) -> Reply {
        match result {
            Ok(value) => value.into(),
            Err(message) => Reply::Error(message),
        }
    }
}

fn divide(Arg(a): Arg<i64>, Arg(b): Arg<i64>) -> Result<String, String> {
    match a.checked_div(b) {
        Some(q) => Ok(format!("{a} / {b} = {q}")),
        None => Err(format!("cannot divide {a} by {b}")),
    }
}
// ANCHOR_END: solution

fn main() {
    let bot = Bot::default().command("div", divide).build();
    for text in ["!div 7 2", "!div 7 0", "!div 7"] {
        println!("{text:<10} {}", bot("ada", text));
    }
}
