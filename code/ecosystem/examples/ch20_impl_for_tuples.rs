// harness: run
//! `#[impl_for_tuples]` (impl-trait-for-tuples 0.2.3): a tuple of extractors is
//! an extractor, written once for every length.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_impl_for_tuples`

use impl_trait_for_tuples::impl_for_tuples;

// ANCHOR: trait
struct Message {
    user: String,
    text: String,
}

trait FromMessage: Sized {
    fn from_message(message: &Message) -> Result<Self, String>;
}

struct User(String);
struct Number(i64);

impl FromMessage for User {
    fn from_message(message: &Message) -> Result<Self, String> {
        Ok(User(message.user.clone()))
    }
}
impl FromMessage for Number {
    fn from_message(message: &Message) -> Result<Self, String> {
        let number = message.text.parse();
        number
            .map(Number)
            .map_err(|e| format!("{e}: {:?}", message.text))
    }
}
// ANCHOR_END: trait

// ANCHOR: tuples
#[impl_for_tuples(1, 12)]
impl FromMessage for Tuple {
    fn from_message(message: &Message) -> Result<Self, String> {
        Ok(for_tuples!( ( #( Tuple::from_message(message)? ),* ) ))
    }
}
// ANCHOR_END: tuples

fn main() {
    // ANCHOR: calls
    let message = |text: &str| Message {
        user: "ada".into(),
        text: text.into(),
    };
    for text in ["42", "many"] {
        match <(User, Number)>::from_message(&message(text)) {
            Ok((User(user), Number(n))) => println!("{user} sent {n}"),
            Err(error) => println!("rejected: {error}"),
        }
    }
    // ANCHOR_END: calls
}
