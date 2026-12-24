# tupled

[![crates.io](https://img.shields.io/crates/v/tupled.svg)](https://crates.io/crates/tupled)
[![docs.rs](https://img.shields.io/docsrs/tupled)](https://docs.rs/tupled)

Accept functions of any signature, and overload your own.

`tupled` is the mechanism behind axum's handlers and Bevy's systems, without the
web server or the game engine. You bring a context, and functions whose arguments
can be extracted from it become handlers. It works in `no_std` programs, with or
without a heap, has no `unsafe` code, and no dependencies outside this repository.

```rust
use tupled::{Context, Endpoint, FromContext, bind};

/// What handlers are called with, and what every call answers.
struct Message { user: &'static str, text: &'static str }
impl Context for Message {
    type Output = String;
}

/// Two extractors.
struct User(&'static str);
impl FromContext<Message> for User {
    fn from_context(message: &mut Message) -> Result<Self, String> {
        Ok(User(message.user))
    }
}
struct Number(i64);
impl FromContext<Message> for Number {
    fn from_context(message: &mut Message) -> Result<Self, String> {
        message.text.parse().map(Number).map_err(|_| "not a number".to_string())
    }
}

/// Handlers: ordinary functions, with the arguments they need.
fn ping() -> &'static str { "pong" }
fn double(User(user): User, Number(n): Number) -> String { format!("{user}: {}", n * 2) }

// One table, no allocation.
static HANDLERS: [&(dyn Endpoint<Message> + Sync); 2] = [&bind(ping), &bind(double)];

let mut message = Message { user: "ada", text: "21" };
assert_eq!(HANDLERS[0].call(&mut message), "pong");
assert_eq!(HANDLERS[1].call(&mut message), "ada: 42");

// A failed extraction is the answer, and the handler does not run.
let mut message = Message { user: "ada", text: "x" };
assert_eq!(HANDLERS[1].call(&mut message), "not a number");
```

If an argument is not an extractor, the compiler names the argument:

```text
error[E0277]: `u32` cannot be extracted from `Message`
```

## Overload sets

The other half of the crate is for your own functions: several clauses under one
name, chosen at compile time by the number and the types of the arguments.

```rust
use tupled::{call, overload};

overload! {
    /// The area of a shape.
    pub fn area {
        (side: f64) -> f64 { side * side }
        (w: f64, h: f64) -> f64 { w * h }
    }
}

assert_eq!(call!(area(3.0)), 9.0);
assert_eq!(call!(area(2.0, 5.0)), 10.0);
```

The attribute `#[overloads]` does the same for the methods of an `impl` block. Two
functions with two names are often the better choice; use a set when the names would
only repeat the types.

The types must be those of a clause. Where there is a choice of clauses, nothing is
converted on the way: a `&String` does not match `&str`, and `area(3)` does not match
`f64`.

## Features

| Feature | Default | Adds |
|---|---|---|
| `alloc` | yes | `boxed`, and `Endpoint` for `Box`, `Rc` and `Arc` |
| `macros` | yes | `#[overloads]`, a procedural macro without dependencies |
| `nightly` | no | call syntax for overload sets, `area(2.0, 5.0)`; needs a nightly compiler |

The crate is always `no_std`. There is no `std` feature, because nothing would need
it. For a program without a heap:

```toml
[dependencies]
tupled = { version = "0.1", default-features = false }
```

## What it does not do

- There is no router. Store endpoints in an array, a `match`, a map or whatever your
  keys need.
- There is no async support of its own. An `Output` that holds a boxed future works.
- Handlers take at most 16 arguments. A tuple of extractors is an extractor, so
  arguments can be grouped.
- Extractors cannot borrow from the context, only copy or take out of it. A context
  may itself hold borrowed data and hand it out.

## Compatibility

The minimum supported Rust version is 1.85, and only a minor release raises it. The
`nightly` feature follows the compiler and is exempt from semantic versioning.

## Background

The crate is built, step by step, in the book [*Overloading Without Overloads*][book],
which explains why each of its traits looks the way it does. Contributions are
welcome, including AI-assisted ones: see [`CONTRIBUTING.md`][contributing].

[book]: https://github.com/ldicocco/rust-overloading-without-overloads
[contributing]: https://github.com/ldicocco/rust-overloading-without-overloads/blob/main/code/tupled/CONTRIBUTING.md

## License

MIT or Apache-2.0, at your option.
