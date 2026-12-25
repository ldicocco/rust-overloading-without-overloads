# Chapter 22 · From Lesson to Library

Chapter 14 ended with a framework generator that works. Suppose a colleague
wants to use it and asks where to get it. The honest answer is "copy the file".
The crate `overload-lab` was written to be read in a book: its names are short,
its traits come out of a macro, and when a handler is wrong, its error message
says that *something* is.

This chapter designs the version that we published. It is called `tupled`, its
source is in `code/tupled/`, and it is a real crate: at the end of Part VII it
is on crates.io. The mechanism is the one you know. What is new is the kind of
question. In a lesson we ask "does it work?". In a library we ask "what happens
when someone else gets it wrong?", "what can we still change next year?", and
"whose job is this, ours or theirs?".

Each answer is a decision, and each decision has a price. We will number them
and say what we gave up, so that you can disagree with us in an informed way,
and so that you can make the list for your own crate.

**In this chapter you will learn:**
- how to decide whether a lesson is worth publishing, and which half of it
- why a library should offer generic traits, and not a macro that writes traits
- how to cut the tuple-dispatch pattern in two, so that the compiler names the
  argument that is wrong
- what `Fn` gives a library that `FnOnce + Clone` does not, and the reverse
- which traits to seal, how to seal a trait that has a blanket impl, and why
- how async handlers work in a crate that does not know about async
- what the overload sets of Chapter 12 needed before strangers could use them
- how to leave things out on purpose

## Is it worth publishing?

A crate has a cost for everyone who finds it: they must read enough to decide
against it. So the first question is what already exists.

Chapter 19 tried the crates that offer *overloading*: each has a good idea, and
none combines named sets, methods, and diagnostics that a user can act on. For
the other half, *handlers for any context*, we searched crates.io again while
writing this chapter, in December 2026, and read the source of three neighbors:

| Crate | What it offers | What it asks for |
|---|---|---|
| `fnroute` 0.1.2 | an axum-style router without the web server | an allocator; its router |
| `cmdreg` 0.2.2 | commands found by a string key | an allocator; its registry |
| `magic-params` 0.1.1 | a macro that writes the two traits for you | one macro call per context |

All three are useful, and all three decide something that we could leave to the
user. Two of them come with a place to keep the handlers. The third writes new
traits for every context, as our own `extractor_framework!` does. None works
without a heap. That is a gap: the *mechanism*, as plain traits, without a
router and without an allocator.

**Decision 1: publish the two halves of the pattern, and nothing around them.**
The crate has handlers for a context of your own, and overload sets for
functions of your own. They belong together because they are one idea seen from
two sides: in both, a tuple of argument types selects an impl. A user of one
half pays almost nothing for the other: a trait that you do not use generates no
code. The alternative, two crates, would have been defensible too. We preferred
one name to remember and one version to keep track of, for about thirteen hundred
lines of code.

**Decision 2: leave out the router, the ready-made extractors and the helper
macros.** A router decides what a key is, how it is matched and what happens
when nothing matches, and those answers differ between a chat bot and a serial
port. A standard `BTreeMap`, an array or a `match` already does the job.
Ready-made extractors would need a context that we know, and the point is that
we do not know it. And `all_tuples!` from Chapter 13 is a tool for writing
crates like this one, not for using them; `variadics_please` (Chapter 20)
publishes it already. A small crate is also easier to keep promises about, and
Chapter 24 is all about promises.

## What a user writes

Before the design, the goal. Here is a chat bot, from
`code/tupled/examples/bot.rs`. The context is a message, and the output is a
reply:

```rust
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
```

Two extractors: who is speaking, and the next word of the message, parsed.

```rust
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
```

The commands are functions whose signatures say what they need:

```rust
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
```

And they go into a standard map:

```rust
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
```

Before you look at the output: `add 2` lacks an argument, and so does `roll`. Do
they get the same answer?

```text
hello    -> hello, ada
add 2 3  -> 5
add 2    -> an argument is missing
add 2 x  -> bad argument: x
roll     -> rolling a die with 6 sides
roll 20  -> rolling a die with 20 sides
version  -> 0.2.2
dance    -> unknown command
```

They do not. `add` takes an `Arg<i64>`, so a missing word ends the call with the
extractor's message. `roll` takes a `Result<Arg<u32>, Reply>`, which says "let
me handle that", and it does. And `dance` never reaches the crate. The map does
not contain it, and what happens then is the bot's business (Decision 2).

Compare this with Chapter 14. There is no `extractor_framework!` invocation. The
traits `Context`, `FromContext` and `Endpoint` are imported from the crate, like
any others. That is our first real design decision.

## Traits, not a macro that writes traits

`extractor_framework!` was the right tool for a book about mechanisms: it kept
the context type concrete, so the generated traits were easy to read. Would it
be the right tool for a crate? Imagine that two people use it. One publishes a
crate of ready-made extractors, and the other writes an application with
handlers. The following program puts both in one file
(`code/compile_fail/ch22_two_frameworks.rs`):

```rust
/// Stands for a crate of ready-made extractors.
pub mod extractors {
    overload_lab::extractor_framework! {
        context = crate::Ctx; output = String; extractor = FromCtx; handler = CtxHandler;
    }
    pub struct Name(pub String);
    impl FromCtx for Name {
        fn extract(_: &mut crate::Ctx) -> Result<Self, String> {
            Ok(Name("ada".to_string()))
        }
    }
}

/// Stands for an application that has handlers.
extractor_framework! {
    context = Ctx; output = String; extractor = FromCtx; handler = CtxHandler;
}

pub fn register<T>(_handler: impl CtxHandler<T>) {}

pub fn caller() {
    register(|extractors::Name(name): extractors::Name| name);
}
```

The context is the same type in both, `Ctx`. `Name` implements `FromCtx`. Does
the handler compile?

```text
error[E0277]: `{closure@compile_fail/ch22_two_frameworks.rs:29:14: 29:56}` is not a handler for this framework
  --> compile_fail/ch22_two_frameworks.rs:29:14
   |
29 |     register(|extractors::Name(name): extractors::Name| name);
   |     -------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `CtxHandler<_>` is not implemented for closure `{closure@compile_fail/ch22_two_frameworks.rs:29:14: 29:56}`
  --> compile_fail/ch22_two_frameworks.rs:29:14
   |
29 |     register(|extractors::Name(name): extractors::Name| name);
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: every argument must implement the framework's extractor trait, the result must convert into its output type, and there can be at most twelve arguments
note: required by a bound in `register`
  --> compile_fail/ch22_two_frameworks.rs:26:35
   |
26 | pub fn register<T>(_handler: impl CtxHandler<T>) {}
   |                                   ^^^^^^^^^^^^^ required by this bound in `register`
```

It does not, and the message is no help. `Name` implements
`extractors::FromCtx`, and the handler needs `FromCtx` from the root of the
application. The two traits have the same name, the same method and the same
author. They are still two traits, because the macro *defined* a trait each time
it ran. A macro that writes traits gives every user a private dialect.

**Decision 3: generic traits, defined once.** `tupled` defines one trait
`FromContext<C>`, with the context as a type parameter. Any number of crates can
implement it for any number of contexts, and they agree on what it means. Three
more things follow. The traits have pages in the documentation, instead of a
macro whose expansion you must imagine. A fix in an impl reaches users when they
update, and is not baked into their crate. And code can be generic over the
context, which Exercise 1 uses. The price is that our users see two type
parameters, `C` and `Args`, where the macro showed them one.

Here is the context (`code/tupled/src/handler.rs`):

```rust
/// What handlers are called with: a request, a message, a command line.
///
/// Implement it for your own type. The context carries the data that extractors
/// read, and `Output` is the one type that every call produces.
///
/// ```
/// struct Message {
///     text: String,
/// }
///
/// impl tupled::Context for Message {
///     type Output = String;
/// }
/// ```
pub trait Context {
    /// The result of a call, whether the handler ran or an extraction failed.
    type Output;
}
```

**Decision 4: the context is a trait with one associated type.** Every framework
of this book has a pair of types: what is read, and what is answered. We could
have made both of them parameters, `FromContext<C, O>` and
`Handler<C, O, Args>`. Then the compiler would have to infer `O` at every
registration, and nothing in a handler determines it: a function that returns
`&'static str` converts into many outputs. An associated type is a *function*
from the context to its output (Chapter 16), so once `C` is known there is
nothing left to infer. The price is that one type can have only one output.
Exercise 1 shows the way around it, a wrapper type.

Could we do without the trait `Context` altogether, and fix the output to a
`Result`? That would be simpler, and wrong for an embedded device whose handlers
answer with one byte. The output is the user's business.

## The pattern in two halves

Now the heart of the crate. In Chapter 7 and in `extractor_framework!`, one impl
per arity did everything: it bounded each argument by the extractor trait,
extracted them, and called the function. Let us look at what that costs. This is
the framework of Chapter 14 with a handler that takes a `u32`, for which there
is no extractor (`code/compile_fail/ch22_lab_wrong_argument.rs`):

```rust
fn greet(Name(name): Name, times: u32) -> String {
    name.repeat(times as usize)
}

pub fn register<T>(_handler: impl CtxHandler<T>) {}

pub fn caller() {
    register(greet);
}
```

```text
error[E0277]: `fn(Name, u32) -> String {greet}` is not a handler for this framework
  --> compile_fail/ch22_lab_wrong_argument.rs:26:14
   |
26 |     register(greet);
   |     -------- ^^^^^ the trait `CtxHandler<_>` is not implemented for fn item `fn(Name, u32) -> String {greet}`
   |     |
   |     required by a bound introduced by this call
   |
   = note: every argument must implement the framework's extractor trait, the result must convert into its output type, and there can be at most twelve arguments
note: required by a bound in `register`
  --> compile_fail/ch22_lab_wrong_argument.rs:23:35
   |
23 | pub fn register<T>(_handler: impl CtxHandler<T>) {}
   |                                   ^^^^^^^^^^^^^ required by this bound in `register`
```

"Is not a handler", and a note that lists everything that could be wrong.
Chapter 18 explained why the compiler stops there. The goal is
`greet: CtxHandler<?T>`, there are thirteen impls, one per arity, and none of
them succeeds. When several candidates fail, rustc does not pick one of them to
complain about.

Chapters 14 and 18 worked around this with helpers that ask one question at a
time. A library can do better, if it asks the questions in a better order. Actix
Web does (Chapter 9): it splits the pattern into a trait that knows about
functions and a trait that knows about requests. Here is that split at its
smallest, for two arities (`code/examples/ch22_two_halves.rs`). The first half
knows functions and nothing about contexts:

```rust
/// Half one knows functions, and nothing about contexts.
trait Function<Args> {
    type Output;
    fn call_with(&self, args: Args) -> Self::Output;
}

impl<F: Fn(A) -> R, A, R> Function<(A,)> for F {
    type Output = R;
    fn call_with(&self, (a,): (A,)) -> R {
        self(a)
    }
}

impl<F: Fn(A, B) -> R, A, B, R> Function<(A, B)> for F {
    type Output = R;
    fn call_with(&self, (a, b): (A, B)) -> R {
        self(a, b)
    }
}
```

This is overlap-free for the reason you know from Chapter 6: the tuples `(A,)`
and `(A, B)` are different types. Notice what is missing: no argument has a
bound. *Every* function of two arguments implements `Function<(A, B)>`.

The second half knows contexts and nothing about functions. A tuple of
extractors is an extractor:

```rust
/// Half two knows contexts, and nothing about functions.
trait FromWords: Sized {
    fn from_words(words: &mut Words) -> Option<Self>;
}

impl FromWords for &'static str {
    fn from_words(words: &mut Words) -> Option<Self> {
        (!words.0.is_empty()).then(|| words.0.remove(0))
    }
}

impl FromWords for u32 {
    fn from_words(words: &mut Words) -> Option<Self> {
        <&str>::from_words(words)?.parse().ok()
    }
}

impl<A: FromWords> FromWords for (A,) {
    fn from_words(words: &mut Words) -> Option<Self> {
        Some((A::from_words(words)?,))
    }
}

impl<A: FromWords, B: FromWords> FromWords for (A, B) {
    fn from_words(words: &mut Words) -> Option<Self> {
        Some((A::from_words(words)?, B::from_words(words)?))
    }
}
```

And the two meet in one generic function, without a macro and without an arity:

```rust
/// The two halves meet in the tuple `Args`. There is one version of this
/// function, for every number of arguments.
fn run<F, Args>(f: F, words: &[&'static str]) -> Option<F::Output>
where
    F: Function<Args>,
    Args: FromWords,
{
    let args = Args::from_words(&mut Words(words.to_vec()))?;
    Some(f.call_with(args))
}

fn main() {
    println!("{:?}", run(|n: u32| n + 1, &["41"]));
    println!(
        "{:?}",
        run(|s: &'static str, n: u32| s.repeat(n as usize), &["ab", "3"])
    );
    println!(
        "{:?}",
        run(|a: (&'static str, u32), b: u32| (a, b), &["x", "1", "2"])
    );
    println!("{:?}", run(|a: u32, b: u32| a + b, &["1"]));
}
```

Before you run it: the third call takes a tuple as its first argument, and we
did nothing to allow that. Does it compile?

```text
Some(42)
Some("ababab")
Some((("x", 1), 2))
None
```

It does. `(&str, u32)` implements `FromWords` like every other pair, so tuples
can be nested. In Bevy this is a documented feature, the way to pass more
parameters than the arity cap allows (Chapter 10). Here it came for free with
the split.

### What the compiler says now

Here is the same mistake as before, with `tupled`
(`code/compile_fail/ch22_wrong_argument.rs`):

```rust
fn greet(Name(name): Name, times: u32) -> String {
    name.repeat(times as usize)
}

pub fn caller() {
    bind::<Ctx, _, _>(greet);
}
```

```text
error[E0277]: `u32` cannot be extracted from `Ctx`
  --> compile_fail/ch22_wrong_argument.rs:23:17
   |
23 |     bind::<Ctx, _, _>(greet);
   |                 ^ an argument of type `u32` is not supported here
   |
   = help: the trait `FromContext<Ctx>` is not implemented for `u32`
   = note: implement `FromContext<Ctx>` for `u32` to use it as an argument
help: the trait `FromContext<Ctx>` is implemented for `Name`
  --> compile_fail/ch22_wrong_argument.rs:11:1
   |
11 | impl FromContext<Ctx> for Name {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: required for `(Name, u32)` to implement `FromContext<Ctx>`
   = note: required for `fn(Name, u32) -> String {greet}` to implement `Handler<Ctx, (Name, u32)>`
note: required by a bound in `bind`
  --> tupled/src/endpoint.rs:89:8
   |
86 | pub const fn bind<C, H, Args>(handler: H) -> Bound<C, H, Args>
...
89 |     H: Handler<C, Args>,
   |        ^^^^^^^^^^^^^^^^ required by this bound in `bind`
```

Read it from the top.

- The headline names the argument: "`u32` cannot be extracted from `Ctx`".
- The caret is under the second `_` of `bind::<Ctx, _, _>`, the place of the
  handler's type. The compiler cannot point into `greet`'s signature, because
  the bound that failed is on `bind`.
- The first note is ours, from `#[diagnostic::on_unimplemented]`, and says what
  to do.
- "is implemented for `Name`" lists the extractors that exist.
- The two "required for" lines are the path from the argument back to the call:
  the tuple `(Name, u32)` needs its elements, and the handler needs the tuple.

Why does it work? The compiler solves the bounds of one impl in turn. The first
goal is `greet: Function<?Args>`. There are seventeen impls, and only one fits
the type of `greet`: the others need another number of arguments. Nothing about
extractors is asked yet, so nothing can fail. `Args` becomes `(Name, u32)`. The
second goal is `(Name, u32): FromContext<Ctx>`, with no unknowns left and
exactly one impl that matches. When there is one candidate, rustc descends into
it, and it arrives at `u32: FromContext<Ctx>`, the real mistake.

**Decision 5: two traits, `Function` and `FromContext`, and a tuple of
extractors is an extractor.** The same bounds, asked in the order "what are the
arguments?" and then "are they any good?", turn the worst diagnostic of the
pattern into a good one. The alternative was the shape of axum, one trait with
everything in one impl. Axum needs that shape, because its last argument is
special; we do not.

Here are the two halves in the crate. `Function` is in
`code/tupled/src/function.rs`:

```rust
/// A function or closure that takes its arguments as one tuple.
///
/// Every `F: Fn(A1, .., An) -> R` with up to sixteen arguments implements
/// `Function<(A1, .., An)>`. For a function item or a closure with annotated
/// parameters, the compiler infers `Args`.
///
/// ```
/// use tupled::Function;
///
/// fn apply<F: Function<Args>, Args>(f: F, args: Args) -> F::Output {
///     f.call_with(args)
/// }
///
/// assert_eq!(apply(|a: i32, b: i32| a + b, (2, 3)), 5);
/// assert_eq!(apply(str::len, ("four",)), 4);
/// ```
///
/// Functions with the same arguments and the same result have a common type,
/// `dyn Function`:
///
/// ```
/// use tupled::Function;
///
/// let steps: [&dyn Function<(u8,), Output = u8>; 2] = [&|n| n + 1, &u8::reverse_bits];
/// assert_eq!(steps.iter().fold(0, |n, step| step.call_with((n,))), 128);
/// ```
///
/// Such an object is called with `call_with`, and is not a function itself. Where one is
/// expected, wrap it in a closure: `|n: u8| steps[0].call_with((n,))`.
///
/// This trait is sealed: other crates can use it and cannot implement it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a function that `tupled` can call",
    label = "expected a function or closure of at most 16 arguments",
    note = "group arguments into tuples to pass more than 16: a tuple of extractors is \
            an extractor"
)]
pub trait Function<Args> {
    /// The result of the function.
    type Output;

    /// Call the function with the elements of `args` as its arguments.
    fn call_with(&self, args: Args) -> Self::Output;

    #[doc(hidden)]
    fn __seal(&self) -> private::Seal;
}
```

Ignore `__seal` for a moment. The impls come from a declarative macro that
writes both halves for one arity, and a recursive one that calls it for every
prefix of a list of names, as in Chapter 13:

```rust
/// Both halves of the pattern for one arity: spread a tuple over the parameters
/// of a function, and extract a tuple from a context.
macro_rules! arity {
    ($($A:ident)*) => {
        #[allow(non_snake_case)]
        impl<Func, Ret, $($A),*> Function<($($A,)*)> for Func
        where
            Func: Fn($($A),*) -> Ret,
        {
            type Output = Ret;

            #[inline]
            fn call_with(&self, ($($A,)*): ($($A,)*)) -> Ret {
                self($($A),*)
            }

            fn __seal(&self) -> private::Seal {
                private::Seal
            }
        }

        /// Extracts the elements from left to right, up to the first failure.
        #[allow(unused_variables)]
        impl<Ctx: Context, $($A: FromContext<Ctx>),*> FromContext<Ctx> for ($($A,)*) {
            #[inline]
            fn from_context(ctx: &mut Ctx) -> Result<Self, Ctx::Output> {
                Ok(($($A::from_context(ctx)?,)*))
            }
        }
    };
}

/// `arity!` for every prefix of a list of names.
macro_rules! arities {
    ([$($done:ident)*]) => { arity!($($done)*); };
    ([$($done:ident)*] $next:ident $($rest:ident)*) => {
        arity!($($done)*);
        arities!([$($done)* $next] $($rest)*);
    };
}

arities!([] A1 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11 A12 A13 A14 A15 A16);
```

With the arities out of the way, a handler needs a single impl
(`code/tupled/src/handler.rs`):

```rust
/// A function that can be called with nothing but a context.
///
/// Implemented for every [`Function`] whose arguments implement [`FromContext`]
/// and whose result converts into the context's output. `Args` is the tuple of the
/// argument types, and the compiler infers it from the function:
///
/// ```
/// # use tupled::{Context, FromContext};
/// # struct Message { text: String }
/// # impl Context for Message { type Output = String; }
/// # struct Text(String);
/// # impl FromContext<Message> for Text {
/// #     fn from_context(message: &mut Message) -> Result<Self, String> {
/// #         Ok(Text(message.text.clone()))
/// #     }
/// # }
/// use tupled::Handler;
///
/// fn run<Args>(handler: impl Handler<Message, Args>, text: &str) -> String {
///     handler.handle(&mut Message { text: text.to_string() })
/// }
///
/// assert_eq!(run(|| "pong", "ping"), "pong");
/// assert_eq!(run(|Text(text): Text| text.to_uppercase(), "ping"), "PING");
/// ```
///
/// This trait is sealed. To write a handler by hand, implement
/// [`Endpoint`](crate::Endpoint), which has no `Args`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a handler for `{C}`",
    label = "not a handler for `{C}`"
)]
pub trait Handler<C: Context, Args> {
    /// Extract the arguments from `ctx` and call the function with them.
    fn handle(&self, ctx: &mut C) -> C::Output;

    #[doc(hidden)]
    fn __seal(&self) -> private::Seal;
}

impl<C, Args, F> Handler<C, Args> for F
where
    C: Context,
    F: Function<Args>,
    Args: FromContext<C>,
    F::Output: Into<C::Output>,
{
    #[inline]
    fn handle(&self, ctx: &mut C) -> C::Output {
        match Args::from_context(ctx) {
            Ok(args) => self.call_with(args).into(),
            Err(output) => output,
        }
    }

    fn __seal(&self) -> private::Seal {
        private::Seal
    }
}
```

`Handler` adds no power: it is a name for three bounds, and a place for a
message. The last `where` clause is the conversion of the result, and it fails
in its own words (`code/compile_fail/ch22_wrong_result.rs`):

```rust
fn length(Name(name): Name) -> usize {
    name.len()
}

pub fn caller() {
    bind::<Ctx, _, _>(length);
}
```

```text
error[E0277]: the trait bound `String: From<usize>` is not satisfied
  --> compile_fail/ch22_wrong_result.rs:23:17
   |
23 |     bind::<Ctx, _, _>(length);
   |                 ^ the trait `From<usize>` is not implemented for `String`
   |
   = help: `String` implements trait `From<T>`:
             From<&String>
             From<&mut str>
             From<&str>
             From<Box<str>>
             From<Cow<'_, str>>
             From<char>
   = note: required for `usize` to implement `Into<String>`
   = note: required for `fn(Name) -> usize {length}` to implement `Handler<Ctx, (Name,)>`
note: required by a bound in `bind`
  --> tupled/src/endpoint.rs:89:8
   |
86 | pub const fn bind<C, H, Args>(handler: H) -> Bound<C, H, Args>
...
```

There is one more way to be wrong: too many arguments. With seventeen, no impl of
`Function` fits, and we are back to the message for the whole handler, with a line
that says which half failed (`code/compile_fail/ch22_too_many_arguments.rs`):

```text
error[E0277]: `fn(Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name) -> String {seventeen}` is not a handler for `Ctx`
  --> compile_fail/ch22_too_many_arguments.rs:27:17
   |
27 |     bind::<Ctx, _, _>(seventeen);
   |                 ^ not a handler for `Ctx`
   |
   = help: the trait `Function<_>` is not implemented for fn item `fn(Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name, Name) -> String {seventeen}`
```

**Decision 6: sixteen arguments, and groups for more.** Sixteen is axum's
number, so nobody who comes from there meets a new limit. Each arity costs two
small impls in the compile time of the crate, and longer lists of impls in the
documentation. Since tuples nest, the limit is not a wall: a test in
`code/tupled/tests/handlers.rs` calls a function with eighteen values in two
groups of nine. We do not make the number configurable. A crate cannot know
which of its features another crate turned on, and "how many arguments may I
have?" should not depend on that.

## Extractors

```rust
/// An extractor: a value that can be built from a context.
///
/// Implement it for every type that handlers may take as an argument. The type
/// may also come from another crate, because the context is yours:
///
/// ```
/// use tupled::{Context, FromContext};
///
/// struct Message {
///     text: String,
/// }
/// impl Context for Message {
///     type Output = String;
/// }
///
/// struct Text(String);
/// impl FromContext<Message> for Text {
///     fn from_context(message: &mut Message) -> Result<Self, String> {
///         Ok(Text(message.text.clone()))
///     }
/// }
///
/// impl FromContext<Message> for u32 {
///     fn from_context(message: &mut Message) -> Result<Self, String> {
///         message.text.parse().map_err(|_| "expected a number".to_string())
///     }
/// }
/// ```
///
/// A tuple of up to sixteen extractors is an extractor, and so is
/// `Result<T, C::Output>` for an extractor `T`: with it, a handler sees the
/// failure instead of not being called.
///
/// Arguments are extracted from left to right, and each extractor may change the
/// context for the next one. That includes extractors that fail, after which a
/// handler with a `Result` goes on. A tuple, for example, does not give back what its
/// first elements took from the context when a later one fails.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be extracted from `{C}`",
    label = "an argument of type `{Self}` is not supported here",
    note = "implement `FromContext<{C}>` for `{Self}` to use it as an argument"
)]
pub trait FromContext<C: Context>: Sized {
    /// Build the value.
    ///
    /// # Errors
    ///
    /// An `Err` is the output of the whole call: the handler does not run.
    fn from_context(ctx: &mut C) -> Result<Self, C::Output>;
}
```

This trait is where users spend their time, and it hides four decisions.

**Decision 7: a failure is an output.** `from_context` returns
`Result<Self, C::Output>`, as in Chapter 14. Axum has one more type here,
`Rejection`, and a conversion from it. That gives each extractor its own error
type, which a handler can match on. It also gives every extractor one more
associated type and every impl one more bound. In a crate whose users write
their own output, we can ask them to give it a case for "bad request" instead.

**Decision 8: extractors get `&mut C`, and run from left to right.** Axum has
two extractor traits: one that borrows the head of the request, and one that
consumes the whole of it, allowed only for the last argument (Chapter 8). The
compiler then guarantees that the body is read once. The price is the marker
type `M`, a second trait, and a rule that every newcomer meets as an error
message. With `&mut C`, a context that has something to give away holds an
`Option` and calls `take()`, or a queue and calls `pop_front()`, as the bot does.
"Taken twice" becomes a run-time answer that the extractor phrases. The order is
part of the documentation and therefore a promise: `add`'s two arguments would
be meaningless without it. Chapter 17 discussed what this rules out, extraction
in parallel.

**Decision 9: an extracted value does not borrow from the context.**
`from_context` takes `&mut C` for a short time, and `Self` cannot mention that
time. So a handler cannot take a `&str` that points into the message; it takes a
`String`, or a type of its own. Bevy allows such borrows with a generic
associated type, `Item<'w, 's>` (Chapter 10), and pays with traits that are
difficult to implement by hand. There is a middle way that costs nothing: the
*context* may borrow, and hand out what it borrows. From the crate's tests:

```rust
/// A context that borrows, and an extractor that borrows from the same place.
struct Line<'a>(&'a str);
impl Context for Line<'_> {
    type Output = usize;
}
struct Word<'a>(&'a str);
impl<'a> FromContext<Line<'a>> for Word<'a> {
    fn from_context(line: &mut Line<'a>) -> Result<Self, usize> {
        let (word, rest) = line.0.split_once(' ').unwrap_or((line.0, ""));
        line.0 = rest;
        Ok(Word(word))
    }
}

#[test]
fn a_context_may_borrow() {
    fn second(_: Word<'_>, Word(word): Word<'_>) -> usize {
        word.len()
    }
    let text = String::from("one three");
    assert_eq!(bind(second).call(&mut Line(&text)), 5);
}
```

`Word<'a>` borrows the text that `Line<'a>` borrows, and not `Line` itself. That
covers parsers and protocol decoders, where the data outlives the call.

**Decision 10: `Result<T, C::Output>` is an extractor, and `Option<T>` is not.**
The first is one impl:

```rust
/// Extracts a `T` and hands a failure to the handler, instead of ending the call.
impl<C: Context, T: FromContext<C>> FromContext<C> for Result<T, C::Output> {
    #[inline]
    fn from_context(ctx: &mut C) -> Result<Self, C::Output> {
        Ok(T::from_context(ctx))
    }
}
```

It cannot surprise anyone: the handler asked for the failure and gets it, whole.
`Option<T>` would throw it away, and Chapter 14 showed how that goes wrong: a
count that is present and malformed is not an absent count. Axum changed its own
rule for `Option` in 0.8 for this reason (Chapter 8). We leave it out, and a
user who knows what "absent" means for their context can write the impl, because
the context is theirs. There is a second reason, which Chapter 24 explains: an
impl like this can be left out now and added in a later breaking release, but it
can never be *removed or added* quietly.

## Calling a handler more than once

Chapter 14's handlers are `FnOnce + Clone`, like axum's, and are cloned before
each call. Actix Web asks for `Fn` (Chapter 9). Which one should a library pick?

`code/examples/ch22_clones.rs` puts the same closure into both. It captures a
value that counts how often it is cloned:

```rust
thread_local!(static CLONES: Cell<u32> = const { Cell::new(0) });

/// Something that a handler captures, and that counts its clones.
struct Settings(&'static str);

impl Clone for Settings {
    fn clone(&self) -> Self {
        CLONES.set(CLONES.get() + 1);
        Settings(self.0)
    }
}

fn main() {
    let settings = Settings("verbose");
    let handler = move || {
        let Settings(mode) = &settings;
        mode.to_string()
    };

    let lab = handler.clone().into_boxed();
    CLONES.set(0);
    for _ in 0..3 {
        lab(&mut Ctx);
    }
    println!("Chapter 14, three calls: {} clones", CLONES.get());

    let endpoint = bind(handler);
    CLONES.set(0);
    for _ in 0..3 {
        endpoint.call(&mut Ctx);
    }
    println!("tupled, three calls:     {} clones", CLONES.get());
}
```

Predict the two numbers, then look:

```text
Chapter 14, three calls: 3 clones
tupled, three calls:     0 clones
```

A clone per call is cheap when the capture is an `Arc`, which is why axum's
users rarely notice. Axum has a good reason for it: the future that a handler
returns must own what it uses, so the handler has to be given away.

**Decision 11: handlers are `Fn`, and are called through `&self`.** Without a
future that must own things, there is no reason to clone. It matters more to us
than speed: a handler that is called through a shared reference can live in a
`static`, which is what makes the crate useful without a heap (Chapter 23). The
price is a closure that moves a captured value out, or changes one
(`code/compile_fail/ch22_changes_a_capture.rs`):

```rust
pub fn caller() {
    let mut calls = 0;
    bind::<Ctx, _, _>(move |Name(name): Name| {
        calls += 1;
        format!("{name} {calls}")
    });
}
```

```text
error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
  --> compile_fail/ch22_changes_a_capture.rs:20:23
   |
20 |     bind::<Ctx, _, _>(move |Name(name): Name| {
   |                 -     ^^^^^^^^^^^^^^^^^^^^^^^ this closure implements `FnMut`, not `Fn`
   |                 |
   |                 the requirement to implement `Fn` derives from here
21 |         calls += 1;
   |         ----- closure is `FnMut` because it mutates the variable `calls` here
```

It is a good error. The compiler points at the closure *and* at the line that
makes it `FnMut`. State that changes belongs in the context, or in a `Cell`, a
`Mutex` or an atomic, where it is visible.

**Decision 12: results convert with the standard `Into`.** Axum has
`IntoResponse`, a trait of its own. That lets axum write impls for types it does
not own, such as `(StatusCode, String)`, and users benefit. We do not know the
output type, so we would have no impls to write, and every user would have to
learn a trait that does what `From` does. The price shows when the output is a
type from another crate: you cannot write `From<usize> for String`. The answer
is a type of your own, such as the bot's `Reply`, with one generic impl that
accepts everything that can be displayed.

**Decision 13: the method is called `handle`, not `call`.** This one came from a
compiler error. The closures that implement `Handler` also implement `Fn`, and
`Fn` has a method named `call`. It is unstable, but it exists, and method lookup
finds it first: `handler.call(&mut ctx)` complains about the wrong trait and an
unstable feature. The traits that the macro of Chapter 14 writes have this flaw.
It does not show there, because the examples call the boxed version, or a
handler behind a generic parameter. `Endpoint`, below, can use the name `call`:
closures do not implement it.

## Forgetting the signature

Handlers of different signatures have different types, and `Handler<C, Args>`
cannot be a trait object for all of them, because `Args` differs. Chapter 7
wrapped each handler in a boxed closure. A library needs something with a name
(`code/tupled/src/endpoint.rs`):

```rust
/// Something that answers a context: a handler whose signature is forgotten.
///
/// Handlers of different signatures have different types. Behind a
/// `dyn Endpoint<C>`, they all have one. [`bind`] makes an endpoint from a
/// handler.
///
/// Implement this trait for your own types to write a handler by hand, or to
/// wrap another one:
///
/// ```
/// use tupled::{Context, Endpoint, bind};
///
/// struct Counter(u32);
/// impl Context for Counter {
///     type Output = u32;
/// }
///
/// /// Counts the calls of `E`.
/// struct Counted<E>(E);
/// impl<E: Endpoint<Counter>> Endpoint<Counter> for Counted<E> {
///     fn call(&self, ctx: &mut Counter) -> u32 {
///         ctx.0 += 1;
///         self.0.call(ctx)
///     }
/// }
///
/// let mut counter = Counter(0);
/// assert_eq!(Counted(bind(|| 7_u32)).call(&mut counter), 7);
/// assert_eq!(counter.0, 1);
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an endpoint for `{C}`",
    note = "use `tupled::bind` to make an endpoint from a function"
)]
pub trait Endpoint<C: Context> {
    /// Answer the context.
    fn call(&self, ctx: &mut C) -> C::Output;
}
```

`Endpoint<C>` is `Handler<C, Args>` without the tag. A small struct makes one
from the other:

```rust
/// A handler together with its context type and its argument types. See [`bind`].
pub struct Bound<C, H, Args> {
    handler: H,
    // `fn(..)`: a `Bound` owns neither a context nor arguments, so they do not
    // decide whether it is `Send` or `Sync`.
    signature: PhantomData<fn(&mut C, Args)>,
}

/// Make an [`Endpoint`] from a function.
///
/// It is a `const fn` and does not allocate, so a table of handlers can be a
/// `static`:
///
/// ```
/// use tupled::{Context, Endpoint, FromContext, bind};
///
/// struct Input(u8);
/// impl Context for Input {
///     type Output = u8;
/// }
/// impl FromContext<Input> for u8 {
///     fn from_context(input: &mut Input) -> Result<Self, u8> {
///         Ok(input.0)
///     }
/// }
///
/// fn zero() -> u8 {
///     0
/// }
/// fn double(n: u8) -> u8 {
///     n * 2
/// }
///
/// static TABLE: [&(dyn Endpoint<Input> + Sync); 2] = [&bind(zero), &bind(double)];
///
/// assert_eq!(TABLE[1].call(&mut Input(21)), 42);
/// ```
#[inline]
pub const fn bind<C, H, Args>(handler: H) -> Bound<C, H, Args>
where
    C: Context,
    H: Handler<C, Args>,
{
    Bound {
        handler,
        signature: PhantomData,
    }
}

impl<C, H, Args> Endpoint<C> for Bound<C, H, Args>
where
    C: Context,
    H: Handler<C, Args>,
{
    #[inline]
    fn call(&self, ctx: &mut C) -> C::Output {
        self.handler.handle(ctx)
    }
}
```

Why does `Bound` carry `C` and `Args` at all? `H` may implement
`Handler<C, Args>` for several choices of them, at least as far as the compiler
knows, and an impl may only use type parameters that its header determines
(E0207, Chapter 6). So the struct remembers the choice, in a `PhantomData`. The
function pointer inside is deliberate: `PhantomData<Args>` would say that a
`Bound` *owns* the arguments, and a handler that takes an `Rc` could not be
shared between threads. It owns none; it will be given some. `fn(&mut C, Args)`
says exactly that. A test holds us to it:

```rust
#[test]
fn a_bound_handler_is_as_shareable_as_the_handler() {
    fn shareable<T: Send + Sync + Copy>(_: &T) {}

    // `*const u8` is neither `Send` nor `Sync`. As an argument type, it does not
    // matter: a `Bound` holds no arguments.
    struct Raw(#[expect(dead_code)] *const u8);
    impl FromContext<Numbers> for Raw {
        fn from_context(_: &mut Numbers) -> Result<Self, String> {
            Ok(Raw(core::ptr::null()))
        }
    }
    let bound = bind::<Numbers, _, _>(|_: Raw| "raw");
    shareable(&bound);
    assert_eq!(bound.call(&mut Numbers::new([])), "raw");
}
```

**Decision 14: `Endpoint` is a separate trait without `Args`, made by a function
`bind`.** Axum's `MethodRouter` and Bevy's `IntoSystem` make the same step. We
chose a free function rather than a method `into_endpoint` on `Handler`, because
every closure implements `Handler`, and a method would show up in the completion
list of every function in the user's program. `bind` is also the place where the
context can be named, `bind::<Ctx, _, _>(f)`, when nothing else determines it.

### Who may implement what

Users implement `Context` and `FromContext`, or there would be no contexts.
Should they be able to implement `Function` and `Handler` too?

Suppose a user could implement `Handler<C, Args>` for a struct of theirs, twice,
with two different `Args`. Then `bind(their_struct)` would be ambiguous, and the
inference that the whole crate relies on would depend on impls that we cannot
see. It would also tie our hands. Every method that we add to an open trait
breaks its implementors, and every blanket impl that we add may overlap with
theirs (Chapter 6). A trait that only we implement is one that we can change.

**Decision 15: seal `Function` and `Handler`, and leave `Context`,
`FromContext`, `Endpoint` and `Overload` open.** The rule: a trait is open if a
user has a reason to implement it. Nobody needs their own way to call a
function. But someone who wants a handler written by hand, or a wrapper that
logs or retries, needs a trait for that, and `Endpoint` is it: no tag, one
method, nothing to infer. The example in its documentation counts the calls of
another endpoint, and Exercise 3 retries one. This is middleware, and the crate
needs no word for it.

The usual way to seal a trait is to give it a supertrait, `Sealed`, that lives in a
private module. Here it would do nothing. The trait
is implemented for *every* closure, so `Sealed` would have to be too, by a
blanket impl `impl<T> Sealed for T`; and then every type is sealed, and none is
kept out.

**Decision 16: seal with a method whose return type has no public name.** The
module `private` in `code/tupled/src/lib.rs` contains one struct:

```rust
/// What seals a trait: its hidden method returns a type that other crates
/// cannot name.
mod private {
    #[derive(Debug)]
    pub struct Seal;
}
```

and the traits have a hidden method `__seal(&self) -> private::Seal`. A user who
tries to implement `Function` meets this (`code/compile_fail/ch22_sealed.rs`):

```rust
pub struct Mine;

impl Function<()> for Mine {
    type Output = u8;
    fn call_with(&self, _: ()) -> u8 {
        0
    }
}
```

```text
error[E0046]: not all trait items implemented, missing: `__seal`
 --> compile_fail/ch22_sealed.rs:8:1
  |
8 | impl Function<()> for Mine {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `__seal` in implementation
  |
  = help: implement the missing item: `fn __seal(&self) -> tupled::private::Seal { todo!() }`
```

The help is generous and suggests a line to add. A user who follows it learns the
rest, as the next program does (`code/compile_fail/ch22_sealed_by_name.rs`):

```text
error[E0603]: module `private` is private
  --> compile_fail/ch22_sealed_by_name.rs:13:33
   |
13 |     fn __seal(&self) -> tupled::private::Seal {
   |                                 ^^^^^^^  ---- struct `Seal` is not publicly re-exported
   |                                 |
   |                                 private module
   |
note: the module `private` is defined here
  --> tupled/src/lib.rs:34:1
   |
34 | mod private {
   | ^^^^^^^^^^^
```

"The module `private` is private." The documentation of both traits says that
they are sealed, and what to use instead, so that nobody has to find out this
way.

The method never uses its `&self`. In version 0.1.0 it had none, and that cost
something that we had not noticed. A function without a receiver cannot be called
through a trait object, so a trait that has one is not *dyn compatible*
(Chapter 2), and `dyn Function<(u8,), Output = u8>` was an error. Yet it is a
useful type: a table of functions that all take a `u8` needs neither a context nor
`bind`. The usual advice is to add `where Self: Sized` to such a method, which takes
it out of the trait object. Here that would break the seal. Current compilers let an
impl for a type *without* a size leave out the methods that ask for one, and so
`impl Function<()> for Mine` would compile if `Mine` contained a `[u8]`. With a
receiver, the method belongs to every impl and to every trait object. The seal holds,
and `dyn` works.

## Async, without async

A handler that is an `async fn` returns a future. Must a crate about handlers
know that? Axum's trait does: its bound is `FnOnce(..) -> Fut, Fut: Future`
(Chapter 9). If we did the same, functions that are not async would need another
impl, and the two would overlap. There would have to be a marker, and a choice
of `Send` or not, and an opinion about boxing.

We already have a conversion of results. `code/examples/ch22_async.rs` puts the
future there. The output is a boxed future, and every future of a text converts
into it:

```rust
/// The output of every call: a future of the text to send.
struct Reply(Pin<Box<dyn Future<Output = String> + Send>>);

impl Context for Request {
    type Output = Reply;
}

/// Every future whose result is text converts into a `Reply`, and an `async fn`
/// returns such a future.
impl<F> From<F> for Reply
where
    F: Future<Output: Into<String>> + Send + 'static,
{
    fn from(future: F) -> Self {
        Reply(Box::pin(async { future.await.into() }))
    }
}
```

Now async functions are handlers, without a word from us:

```rust
struct Path(&'static str);

impl FromContext<Request> for Path {
    fn from_context(request: &mut Request) -> Result<Self, Reply> {
        match request.path {
            "" => Err(ready("no path").into()),
            path => Ok(Path(path)),
        }
    }
}

async fn show(Path(path): Path) -> String {
    let size = async { path.len() }.await;
    format!("{path} has {size} characters")
}

async fn health() -> &'static str {
    "healthy"
}
```

```rust
let endpoints: [BoxEndpoint<Request>; 2] = [boxed(show), boxed(health)];
for path in ["/users", ""] {
    for endpoint in &endpoints {
        let Reply(future) = endpoint.call(&mut Request { path });
        println!("{path:?}: {}", block_on(future));
    }
}
```

```text
"/users": /users has 6 characters
"/users": healthy
"": no path
"": healthy
```

The empty path fails in the extractor, before any future of `show` exists, and
the failure is a future too: `ready("no path").into()`. The function `block_on`
in the example stands for a real runtime.

**Decision 17: no async support, and a documented way to have it.** The ten
lines above are the user's, and so are the choices in them: `Send` or not, boxed
or not, which text type. What the design cannot do is an *extractor* that waits,
for example for the body of a request to arrive. A crate for web servers needs
that, and web servers have axum. We would rather say so in the README than grow
a second set of traits.

## Overload sets for strangers

The other half of the crate comes from Chapter 12: a trait `Overload<Args>`, a
macro `overload!` with one clause per signature, and a macro for calls. It
needed less new design and more care. Here it is in use, from
`code/tupled/examples/shapes.rs`:

```rust
overload! {
    /// The area of a shape.
    fn area {
        /// A square.
        (side: f64) -> f64 { side * side }
        /// A rectangle.
        (w: f64, h: f64) -> f64 { w * h }
        (shape: &Shape) -> f64 { call!(area(shape.w, shape.h)) }
    }
}
```

In `overload-lab`, `area` was a unit struct. In `tupled` it is two things
(`code/tupled/src/macros.rs`):

```rust
/// Define a named overload set.
///
/// ```
/// use tupled::{call, overload};
///
/// overload! {
///     /// The area of a shape.
///     pub fn area {
///         /// A square.
///         (side: f64) -> f64 { side * side }
///         /// A rectangle.
///         (w: f64, h: f64) -> f64 { w * h }
///         (name: &str) -> String { format!("the area of {name}") }
///     }
/// }
///
/// assert_eq!(call!(area(3.0)), 9.0);
/// assert_eq!(call!(area(2.0, 5.0)), 10.0);
/// assert_eq!(call!(area("a circle")), "the area of a circle");
/// ```
///
/// The macro defines two items with the name of the set: a type, which implements
/// [`Overload`](crate::Overload) once per clause, and a constant, the
/// [`Set`](crate::Set) that you call. `use shapes::area;` imports both. Doc
/// comments, `#[cfg(..)]` and lint levels such as `#[allow(..)]` are allowed on the
/// set and on each clause. To deprecate a set, add `#[allow(deprecated)]` to it as
/// well, because its own definition uses its name.
///
/// # Limitations
///
/// - Parameters are plain names, and clauses are not generic. Implement
///   [`Overload`](crate::Overload) by hand for a generic clause, or for one that
///   returns a borrow of its arguments.
/// - A clause cannot take or return an `impl Trait`.
/// - The name of the set cannot be reused for a local variable in its scope, as
///   with every constant.
/// - The set is closed: other crates cannot add clauses.
#[macro_export]
macro_rules! overload {
    (
        $(#[$meta:meta])*
        $vis:vis fn $name:ident {
            $(
                $(#[$clause_meta:meta])*
                ( $($arg:ident : $ty:ty),* $(,)? ) $(-> $ret:ty)? $body:block
            )+
        }
    ) => {
        $(#[$meta])*
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        $vis struct $name {}

        $(#[$meta])*
        #[allow(non_upper_case_globals)]
        $vis const $name: $crate::Set<$name> = $crate::Set::new($name {});

        // One item around the clauses, so that the attributes of the set reach them.
        $(#[$meta])*
        const _: () = {
            $(
                $(#[$clause_meta])*
                impl $crate::Overload<( $($ty,)* )> for $name {
                    type Output = $crate::__output!($($ret)?);

                    #[inline]
                    fn call(&self, ( $($arg,)* ): ( $($ty,)* )) -> Self::Output $body
                }
            )+
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __output {
    () => {
        ()
    };
    ($ret:ty) => {
        $ret
    };
}
```

The macro defines a type `area`, which has the clauses, and a constant `area`,
of type `Set<area>`. Types and values live in different namespaces, so both can
have the name, and `use shapes::area;` imports both. `Set` is a struct of our
crate (`code/tupled/src/set.rs`):

```rust
/// An overload set as a value: what the name defined by
/// [`overload!`](crate::overload!) stands for.
///
/// `S` implements [`Overload`] once per clause. A `Set` can be stored and passed
/// to generic code like any other value:
///
/// ```
/// use tupled::{Overload, Set, overload};
///
/// overload! {
///     fn size {
///         (s: &str) -> usize { s.len() }
///         (n: u64) -> usize { n.to_string().len() }
///     }
/// }
///
/// fn total<S>(measure: Set<S>) -> usize
/// where
///     S: Overload<(&'static str,), Output = usize> + Overload<(u64,), Output = usize>,
/// {
///     measure.call(("abc",)) + measure.call((1234,))
/// }
///
/// assert_eq!(total(size), 7);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Set<S>(S);

impl<S> Set<S> {
    /// A set with the clauses of `clauses`.
    #[inline]
    pub const fn new(clauses: S) -> Self {
        Self(clauses)
    }

    /// Call the clause for `Args`. [`call!`](crate::call!) writes the tuple for
    /// you.
    #[inline]
    pub fn call<Args>(&self, args: Args) -> S::Output
    where
        S: Overload<Args>,
    {
        self.0.call(args)
    }
}
```

**Decision 18: an overload set is a value of our type `Set<S>`.** Why the
wrapper? With a plain unit struct, calling a clause means
`Overload::call(&area, (3.0,))`, and the trait must be in scope or named. `Set`
has an inherent method `call`, so a set works without an import, in generic code
too. The real reason is in Chapter 23: a type that belongs to our crate can be
given real call syntax *by our crate*, and a type that belongs to the user
cannot.

The price is a constant with a lowercase name, and a constant can be a pattern. That
shows in an innocent program (`code/compile_fail/ch22_name_is_a_constant.rs`):

```rust
overload! {
    pub fn area {
        (side: f64) -> f64 { side * side }
        (w: f64, h: f64) -> f64 { w * h }
    }
}

pub fn caller() {
    let area = call!(area(3.0));
}
```

What does `let area = ..` do, when a constant `area` is in scope?

```text
error[E0308]: mismatched types
  --> compile_fail/ch22_name_is_a_constant.rs:14:9
   |
 6 | / overload! {
 7 | |     pub fn area {
 8 | |         (side: f64) -> f64 { side * side }
 9 | |         (w: f64, h: f64) -> f64 { w * h }
10 | |     }
11 | | }
   | |_- constant defined here
...
14 |       let area = call!(area(3.0));
   |           ^^^^   ---------------- this expression has type `f64`
   |           |
   |           expected `f64`, found `Set<area>`
   |           `area` is interpreted as a constant, not a new binding
   |
   = note: expected type `f64`
            found struct `Set<area>`
help: introduce a new binding instead
   |
14 |     let other_area = call!(area(3.0));
   |         ++++++
```

"`area` is interpreted as a constant, not a new binding." The unit struct of
Chapter 12 has the same problem, since the name of a unit struct is a constant
too. The compiler explains it well and proposes the fix, so we documented the
limitation instead of fighting it.

What changed inside the macro is what a stranger would trip over: a clause may
omit its return type, as a function may; `///` and `#[cfg(..)]` work on each
clause and on the whole set; the set implements the common traits; and
everything is reached through `$crate`, so that the macro works when the user
has renamed the crate or defined an `Overload` of their own.

Look at the `const _` around the impls. Our first version did not have it, and
the attributes of the set were copied to the type and to the constant only. With
`#[cfg(..)]` on a set, both disappeared and the impls stayed, for a type that no
longer existed. The impls cannot repeat `$meta` themselves, because a macro
cannot use a list inside the repetition of another. One item around all of them
needs the list only once.

**Decision 19: the call macro is `call!`, and it covers every form of a call.**
`ov!` was a good name in a book that uses it a hundred times. In someone else's
program a two-letter macro is a riddle, and `call!(area(2.0, 5.0))` reads as
what it does. The forms:

```rust
/// Call an overload set or an overloaded method with separate arguments.
///
/// | You write                    | It expands to               |
/// |------------------------------|-----------------------------|
/// | `call!(area(a, b))`          | `area.call((a, b,))`        |
/// | `call!((shapes::area)(a))`   | `(shapes::area).call((a,))` |
/// | `call!(self.shape.scale(k))` | `self.shape.scale((k,))`    |
/// | `call!(Shape::new(a))`       | `Shape::new((a,))`          |
///
/// The first two are for sets defined with [`overload!`](crate::overload!), and
/// the last two for methods defined with `#[overloads]`. A set that is not in
/// scope by its own name needs the parentheses of the second form, because a path
/// followed by arguments is an associated function. For a call in any other form, such
/// as `make_shape().scale(k)`, write the tuple yourself.
#[macro_export]
macro_rules! call {
    ($set:ident ( $($arg:expr),* $(,)? )) => {
        $set.call(( $($arg,)* ))
    };
    (( $set:expr ) ( $($arg:expr),* $(,)? )) => {
        ($set).call(( $($arg,)* ))
    };
    ($value:ident $(. $segment:tt)+ ( $($arg:expr),* $(,)? )) => {
        $value $(. $segment)+ (( $($arg,)* ))
    };
    ($head:ident $(:: $segment:ident)+ ( $($arg:expr),* $(,)? )) => {
        $head $(:: $segment)+ (( $($arg,)* ))
    };
}
```

Chapter 12's `ov!` accepted `shape.scale(k)` and not `self.shape.scale(k)`,
which in real programs is the common case. The third rule takes any number of
segments. The second rule, `call!((shapes::area)(a))`, exists because a path
followed by arguments is already taken, by associated functions such as
`Shape::new(a)`. A macro sees tokens and cannot tell a set from a type.

The set is as informative as the handlers when a call is wrong
(`code/compile_fail/ch22_no_clause.rs`):

```rust
overload! {
    pub fn area {
        (side: f64) -> f64 { side * side }
        (w: f64, h: f64) -> f64 { w * h }
    }
}

pub fn caller() {
    call!(area("a circle"));
}
```

```text
error[E0277]: `area` has no overload for the arguments `(&str,)`
  --> compile_fail/ch22_no_clause.rs:14:5
   |
14 |     call!(area("a circle"));
   |     ^^^^^^^^^^^^^^^^^^^^^^^
   |     |
   |     no overload of `area` takes these arguments
   |     required by a bound introduced by this call
   |
help: the trait `Overload<(&str,)>` is not implemented for `area`
  --> compile_fail/ch22_no_clause.rs:6:1
   |
 6 | / overload! {
 7 | |     pub fn area {
 8 | |         (side: f64) -> f64 { side * side }
 9 | |         (w: f64, h: f64) -> f64 { w * h }
10 | |     }
11 | | }
   | |_^
help: `area` implements trait `Overload<Args>`
  --> compile_fail/ch22_no_clause.rs:6:1
   |
 6 | / overload! {
 7 | |     pub fn area {
 8 | |         (side: f64) -> f64 { side * side }
 9 | |         (w: f64, h: f64) -> f64 { w * h }
10 | |     }
11 | | }
   | | ^
   | | |
   | |_`Overload<(f64, f64)>`
   |   `Overload<(f64,)>`
note: required by a bound in `Set::<S>::call`
```

The headline has the arguments, and the last block has the signatures that
exist. This is the list that a C++ compiler prints as "candidates".

### Methods

`#[overloads]` does the same for methods, and has moved from `overload-macros`
to `tupled-macros` with a list of repairs:

```rust
struct Shape {
    w: f64,
    h: f64,
}

#[overloads]
impl Shape {
    fn new(side: f64) -> Self {
        Shape { w: side, h: side }
    }
    fn new(w: f64, h: f64) -> Self {
        Shape { w, h }
    }
    fn scale(&mut self, k: f64) {
        self.scale((k, k));
    }
    fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }
}
```

Chapter 12 made a point that a library author should take to heart: where an
error points is the macro author's choice. The attribute in `overload-macros`
accepted some methods that could not work, and let the compiler complain about
the generated impl. A user should never have to read generated code. So:

**Decision 20: a macro reports mistakes in the user's words, at the user's
code.** Two clauses with the same argument types cannot coexist
(`code/compile_fail/ch22_conflicting_clauses.rs`):

```rust
pub struct Shape(f64);

#[overloads]
impl Shape {
    pub fn scale(&mut self, k: f64) {
        self.0 *= k;
    }
    pub fn scale(&mut self, divisor: f64) {
        self.0 /= divisor;
    }
}
```

```text
error[E0119]: conflicting implementations of trait `__overload_Shape_scale<(f64,)>` for type `Shape`
  --> compile_fail/ch22_conflicting_clauses.rs:8:1
   |
 8 |    #[overloads]
   |    ^-----------
   |    |
   |  __in this attribute macro expansion
   | | _|
   | ||
 9 | || impl Shape {
10 | ||     pub fn scale(&mut self, k: f64) {
   | ||________________- first implementation here
11 | |          self.0 *= k;
12 | |      }
13 | |      pub fn scale(&mut self, divisor: f64) {
   | |_________________^ conflicting implementation for `Shape`
   |
   = note: this error originates in the attribute macro `overloads` (in Nightly builds, run with -Z macro-backtrace for more info)
```

This is the compiler's own error, E0119, and its two labels end at the names of
the two methods. They do because the macro gives the header of each generated
impl the *span* of the method's name. With default spans, both labels were on
the attribute, which helps nobody who has twelve clauses.

Other mistakes would surface as nonsense, and the macro catches them first
(`code/compile_fail/ch22_borrowed_output.rs`):

```rust
pub struct Words(Vec<String>);

#[overloads]
impl Words {
    pub fn get(&self) -> &str {
        &self.0[0]
    }
    pub fn get(&self, index: usize) -> &str {
        &self.0[index]
    }
}
```

```text
error: an overloaded method cannot return a borrow without a named lifetime: name the lifetime of the argument it borrows from, or return an owned value
  --> compile_fail/ch22_borrowed_output.rs:10:26
   |
10 |     pub fn get(&self) -> &str {
   |                          ^
```

The message says what to do instead. A borrow of an *argument* can be returned,
if the clause gives it a name, as in `fn first<'a>(&self, text: &'a str) -> &'a
str`: the lifetime is then part of the argument tuple, and the impl may use it. A
borrow of `self` cannot, because `self` is not in the tuple.

One mistake would not surface at all. The generated method has a single
visibility. If the first clause is `pub` and the second is private, whose should
it be? Our first version took that of the first clause, and so a function that its
author had kept private could be called by everyone. A macro must not decide such a
thing in silence. Now all clauses of a name must have the same visibility, and the
macro says so. It is also the safe side to begin on: a rule can be relaxed in a
later release, and cannot be introduced in one without breaking programs.

The same question has to be asked of the hidden trait. Ours was `pub`, always. Then
anyone could import `__overload_Vault_open` and call its method `__call`, however
private `open` was; and a private method could not return a private type, because a
public trait may not mention one (E0446). The trait now has the visibility of the
clauses. What a macro generates is code like any other, and `#[doc(hidden)]` hides it
from readers, not from the compiler.

The same check covers `impl Trait` in arguments and results. A `where` clause on
the impl block, `#[cfg(..)]` on a clause, `#[must_use]` and `#[track_caller]` now
work, and the documentation of all clauses is collected on the one method that the
user sees.

Attributes with conditions are harder than they look. When an attribute macro runs,
the `#[cfg(..)]` and `#[cfg_attr(..)]` *inside* its item have not been decided yet.
They are tokens like all others, and the macro cannot ask whether `unix` holds. In
version 0.1.0, a `#[must_use]` on a clause went to the generated method even if a
`#[cfg(..)]` removed the clause, and one inside of a `#[cfg_attr(..)]` was not found
at all. The macro cannot decide a condition, but it can pass it on. A clause with
`#[cfg(unix)]` and `#[must_use]` now gives the method a
`#[cfg_attr(unix, must_use)]`, and the compiler decides later, as it would have
done without us. The documentation of a clause takes the same way.

This has four traps. The first is a clause with two conditions, `#[cfg(a)]` and
`#[cfg(b)]`. We joined them in a `cfg_attr(all(a, b), ..)`, which looks like the same
thing. But the compiler stops at the first `#[cfg]` that does not hold, while it checks
everything inside of an `all`. If `b` is a condition that only a nightly compiler knows,
and `a` says that there is one, the first form is accepted on stable and the second is an
error. A reviewer found this before the release: with our correction, a program that had
worked would have stopped compiling after a `cargo update`. The conditions are now nested,
`cfg_attr(a, cfg_attr(b, ..))`, and keep their order.

The second trap is the position of an attribute. One that the macro builds anew needs
the position of the original, down to the `#`. Otherwise the compiler takes it for code
of the macro, and many lints are silent about such code. A `#[deprecated]` on a clause,
for example, has no effect, and the user would never hear of it.

The third trap is a condition that is no condition. Whoever writes `feature("bright")`
for `feature = "bright"` gets an error from the compiler. If the macro repeats the
mistake on the generated method, there is a second error, which points at
`#[overloads]` and explains nothing. So the macro looks at the form of a condition
before it repeats it. From this block

```rust
#[overloads]
impl Lamp {
    /// Full brightness.
    #[cfg(feature("bright"))]
    pub fn on(&self) {}
    pub fn on(&self, _level: u8) {}
}
```

only the compiler's own message is left:

```text
error[E0539]: malformed `cfg` attribute input
  --> compile_fail/ch22_invalid_condition.rs:11:7
   |
11 |     #[cfg(feature("bright"))]
   |       ^^^^-----------------^
   |           |
   |           valid arguments are `any`, `all`, `not` or `target`
   |
   = note: for more information, visit <https://doc.rust-lang.org/reference/conditional-compilation.html#the-cfg-attribute>
help: must be of the form
   |
11 -     #[cfg(feature("bright"))]
11 +     #[cfg(predicate)]
   |
```

The fourth trap is a condition that disappears. Two clauses may have a `#[must_use]`, and
the method can have only one, so the macro chooses. If one of them has no condition, the
choice is easy. But what happens to the other one? In this block, somebody meant `unix`:

```rust
#[overloads]
impl Lamp {
    #[must_use]
    pub fn level(&self) -> u8 {
        10
    }
    #[cfg_attr(unix_like, must_use)]
    pub fn level(&self, max: u8) -> u8 {
        max.min(10)
    }
}
```

Cargo tells the compiler which conditions exist, and the compiler warns about all others.
It can only warn about what it sees. In versions 0.2.0 and 0.2.1, the macro dropped the
second attribute together with its condition, and this block compiled without a word. Now
the body of the generated method begins with an empty constant for each such clause. The
constant has all the conditions of the clause, in their order, and none of the
attributes. Here that is `#[cfg_attr(unix_like, cfg(true))]`, which has no effect, whether
the condition holds or not. But the compiler has to look at it (the program makes the
warning an error, with `#![deny(unexpected_cfgs)]`):

```text
error: unexpected `cfg` condition name: `unix_like`
  --> compile_fail/ch22_misspelled_condition.rs:15:16
   |
15 |     #[cfg_attr(unix_like, must_use)]
   |                ^^^^^^^^^
   |
   = help: to expect this configuration use `--check-cfg=cfg(unix_like)`
   = note: see <https://doc.rust-lang.org/nightly/rustc/check-cfg.html> for more information about checking conditional configuration
note: the lint level is defined here
  --> compile_fail/ch22_misspelled_condition.rs:3:9
   |
 3 | #![deny(unexpected_cfgs)]
   |         ^^^^^^^^^^^^^^^
```

What did not change is that `shape.scale((3.0,))` takes a tuple. Without
`call!`, the tuple shows. Chapter 12 explained why: a method is one item with
one signature. We could have hidden it behind generated names, `scale_1` and
`scale_2`, and then it would no longer be overloading.

**Decision 21: no dependencies, also for the macros.** `tupled-macros` parses
the impl block with the compiler's `proc_macro` crate and a few hundred lines of
its own. With `syn` it would be shorter and would know all of Rust's grammar.
But a user of a small crate would compile a large one, and wait for it. Most of
Rust's grammar does not matter here: the macro has to find names, arguments and
results, and passes everything else through untouched. If it ever needs to
understand expressions, this decision should be reversed.

This decision has a price that we first underestimated. A parser of one's own is
wrong where nobody has looked. For the last review before the release, we wrote
small programs that are valid Rust and slightly unusual, and the macro rejected
or misread more than ten of them: `mut self` as the receiver, a method called
`r#match`, an argument of the type `self::Kind`, a constant of the type
`fn(u8) -> u8`, the braces of `Array<{ 1 + 1 }>`, a block whose types come from a
`macro_rules!` macro. No user had complained, because there were no users. The
programs are now tests, in `code/tupled/tests/methods.rs`. If you write a parser,
write such a list on the first day.

The list was still too short. Two more programs turned up after the release of 0.2.0,
both with a `macro_rules!` macro that puts methods of its caller into the block. In the
first, they arrive as `$($item:item)*`. Each of them is then a single token, a group with
invisible delimiters, and our macro did not look for a method in it. In the second, they
arrive token by token, and the compiler could not find `self` (E0424). In a
`macro_rules!` macro, a variable belongs to the place where it was written, so that names
of the macro and names of its caller cannot be mixed up. `self` follows the same rule.
The receiver came from the caller, and the `self` in our generated method from the macro:
two variables that look alike. The generated method now uses the token of the receiver.

## Common confusions

- **"A generic trait and a trait written by a macro are the same thing."** They
  produce the same machine code. But a macro defines a *new* trait at each use,
  and two crates that use it cannot share extractors. A generic trait is one
  trait for everybody.
- **"Splitting the trait in two makes handlers more general."** The same
  functions are accepted. What changes is the order in which the compiler asks,
  and thereby which failure it can name.
- **"`Fn` is better than `FnOnce + Clone`."** It is better *here*, because our
  calls end before the next one starts and handlers live in tables. Axum's calls
  produce futures that outlive them.
- **"A sealed trait cannot be used by others."** It can be used in bounds,
  called, and relied on. Only impls are reserved. The seal is not about secrecy;
  it is about which changes we can still make.
- **"Leaving something out means the crate is unfinished."** Everything public
  must be kept working. What is left out can be added when someone needs it, and
  what is in cannot be taken back.

## Summary

- Publish what is missing, and only that. `tupled` is the mechanism of handlers
  and of overload sets, without a router and without ready-made extractors.
- A macro that writes traits gives each user their own. A library defines
  generic traits once.
- `Function<Args>` spreads a tuple over a function, `FromContext<C>` extracts a
  tuple from a context, and `Handler` joins them in a single impl. In this
  order, the compiler names the argument that is wrong.
- `Fn` through `&self` needs no clones and works in a `static`. `FnOnce + Clone`
  accepts more closures, and suits futures.
- `Endpoint<C>` is a handler without its tag: a trait object, and the open trait
  for hand-written handlers and wrappers.
- Seal a trait when nobody has a reason to implement it. With a blanket impl, a
  supertrait does not seal; a hidden method with an unnameable type does.
- Async needs no support if the output may be a future.
- An overload set is a constant of the crate's own type `Set<S>`, which Chapter
  23 will need.
- A macro's error messages are part of its interface: spans at the user's code,
  and its own words for mistakes that the compiler would explain in terms of
  generated code.

## Exercises

1. **Two outputs.** One `Request` should be answered with a `String` in one
   place and with a `bool` in another, and `Context` allows one output. Define
   two contexts that borrow a `Request`, and *one* extractor `User(String)` that
   works for both.
   *Hint:* give the two contexts a common trait, and write an impl that is
   generic over `C`.
2. **Predict the diagnostic.** `Line` has an extractor `Text(String)`. What does
   the compiler say about `bind::<Line, _, _>(|text: &'static str| text.len())`?
   Would writing the missing impl be a good idea?
   *Hint:* who would own the text?
3. **A wrapper.** Write `Retry<E>`, an endpoint that calls another endpoint up
   to `times` times, until the output is `Ok`. Can a `Retry` be stored in a
   `static`?
   *Hint:* `Endpoint` is open. The number of the attempt is something the
   context can carry.
4. **A generic clause.** `overload!` cannot write a clause with a type
   parameter. Define a set `count` for a `&str` and for a range `(u32, u32)`,
   and add a clause for `&[T]` by hand. Then try a clause for every
   `I: IntoIterator` instead. Why is it rejected, although `&str` is not an
   iterator?
   *Hint:* Chapter 6, and the word "future" in the note.
5. **Defend the seal.** A user asks you to open `Handler`, because they want to
   register a struct that has a method instead of a function. Write the answer:
   what can they do today, and what would break if you agreed?
   *Hint:* think of `bind(their_struct)` when the struct has two impls.
