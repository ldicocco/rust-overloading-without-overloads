// harness: run
//! Chapter 20, Exercise 3: axum's shape (the last argument may consume the
//! message) with `#[typle]`.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_ex3_last_is_different`

use typle::typle;

struct Message {
    user: String,
    text: String,
}

// ANCHOR: solution
trait FromParts {
    fn from_parts(message: &Message) -> Self;
}
trait FromWhole {
    fn from_whole(message: Message) -> Self;
}
trait Handler<Args> {
    fn handle(&self, message: Message) -> String;
}

#[typle(Tuple for 1..=8)]
impl<F, Args> Handler<Args> for F
where
    Args: Tuple,
    Args<{ ..Args::LAST }>: FromParts, // all but the last
    Args<{ Args::LAST }>: FromWhole,   // the last
    F: Fn(typle!(i in .. => Args<{i}>)) -> String,
{
    #[allow(clippy::redundant_locals)]
    fn handle(&self, message: Message) -> String {
        self(
            typle!(i in ..Args::LAST => Args::<{i}>::from_parts(&message)),
            Args::<{ Args::LAST }>::from_whole(message),
        )
    }
}
// ANCHOR_END: solution

struct User(String);
struct Body(String);
impl FromParts for User {
    fn from_parts(message: &Message) -> Self {
        User(message.user.clone())
    }
}
impl FromWhole for Body {
    fn from_whole(message: Message) -> Self {
        Body(message.text) // moved, not cloned
    }
}

fn run<Args, H: Handler<Args>>(handler: H) -> String {
    handler.handle(Message {
        user: "ada".into(),
        text: "hello".into(),
    })
}

fn main() {
    println!("{}", run(|Body(b): Body| b));
    println!(
        "{}",
        run(|User(u): User, Body(b): Body| format!("{u}: {b}"))
    );
}
