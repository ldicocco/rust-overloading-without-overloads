# Chapter 7 · The Tuple-Dispatch Pattern, Step by Step

Here is the program this chapter builds. It is a chat bot: people type commands
such as `!roll 3 6` or `!whoami` into a channel, and the bot answers. Each
command is handled by an ordinary function or closure, and each of those has a
different signature:

```rust
let motd = String::from("welcome to #general");
let bot = Bot::default()
    .command("ping", ping)
    .command("roll", roll)
    .command("shutdown", shutdown)
    .command("motd", move || motd)
    .command("whoami", |User(name): User| format!("you are {name}"));
```

`ping` takes nothing. `roll` takes two numbers parsed from the message. The
`motd` closure gives away a string it captured. The `whoami` closure takes the
name of whoever sent the message. And yet there is only one method,
`command`, and it accepts them all. Rust has no overloading, so `command` cannot
have five signatures. It has exactly one, and it is generic.

Chapter 5 gave us the key fact: a bound such as `F: Fn(A, B) -> R` lets the
compiler read the parameter types of any function. Chapter 6 gave us the
trick that lets several blanket impls of one trait live side by side: a type
parameter whose only job is to keep them apart. In this chapter we put the two
together and build a small framework from nothing, in seven steps. Every step
is a complete program that you can run, and every time the compiler objects, we
read its objection together. By the end you will have written, line by line,
the same machinery that axum and Bevy are built on, and the next four chapters
will mostly be a matter of recognizing it.

**In this chapter you will learn:**
- what a *context* and an *extractor* are, and how to turn "a function whose
  arguments can be built from a message" into a trait
- why a handler trait needs a type parameter even for one arity (E0207)
- why the shape of that parameter, the *tag*, matters, and how a reasonable
  change can make two impls overlap (E0119)
- how a declarative macro writes one impl per arity
- how extraction can fail and short-circuit the call, and how results are
  converted into one reply type
- how to *erase* handlers of different types into one collection, and why
  frameworks take handlers as `FnOnce + Clone`
- how to read the errors a framework like this produces when a handler does not
  fit
- the pattern stated in general, and how axum, Actix Web and Bevy choose their
  tags

## Step 1: a context and its extractors

Everything a command handler could want to know is in the message the bot
received. We call that value the *context*: the thing that arguments are
extracted from. For a web framework it is the HTTP request; for Bevy it is the
world; for us it is a chat message. The first version is three strings and a
trait (the full program is in `code/examples/ch07_step1_extractors.rs`):

```rust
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
```

A type that implements `FromMessage` is an *extractor*: a type whose values can
be built from the context. Here are three, each a one-field wrapper around a
piece of the message:

```rust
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
```

Why wrap a `String` in `User` instead of extracting a `String`? Because the
type is the only thing the framework will look at. A handler that takes two
`String`s gives the framework no way to know which one is the user and which
one is the channel; a handler that takes a `User` and a `Channel` does. In this
pattern, *types carry meaning*, and newtypes are cheap.

Handlers are plain functions whose parameters are extractors. Rust lets a
function destructure its arguments right in the parameter list, so
`User(name): User` means "an argument of type `User`, whose field I will call
`name`":

```rust
fn greet(User(name): User) -> String {
    format!("hello, {name}")
}

fn echo(Channel(channel): Channel, Text(text): Text) -> String {
    format!("[{channel}] {text}")
}
```

For now we call them by hand:

```rust
// For every parameter: build a value of its type from the message.
println!("{}", greet(User::from_message(&msg)));
println!(
    "{}",
    echo(Channel::from_message(&msg), Text::from_message(&msg))
);
```

```text
hello, ada
[general] !echo hi there
```

Look at the calling code rather than at the output. It is completely
mechanical: for every parameter, take its type and call that type's
`from_message`. The compiler knows the type of every parameter of `greet` and
`echo`, and Chapter 5 showed that a generic bound lets it tell us. What we want
is a single generic function, `dispatch(handler, &msg)`, that writes this
calling code for any handler. That is a function that is overloaded on the
*shape* of its argument, and Rust's tool for that is a trait.

## Step 2: one arity, and a parameter the impl cannot pin down

Let us start small: a trait for handlers of one argument. The obvious first
attempt has no type parameters, and implements the trait for every function
type `F` that takes some extractor `A` (`code/compile_fail/ch07_step2_unconstrained.rs`):

```rust
pub trait Handler {
    fn call(&self, msg: &Message) -> String;
}

impl<F, A> Handler for F
where
    F: Fn(A) -> String,
    A: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg))
    }
}
```

Before you read on: the bounds say exactly what we mean, and the body calls
`A::from_message` and passes the result to `self`. Does it compile?

```text
error[E0207]: the type parameter `A` is not constrained by the impl trait, self type, or predicates
  --> compile_fail/ch07_step2_unconstrained.rs:17:9
   |
17 | impl<F, A> Handler for F
   |         ^ unconstrained type parameter
```

It does not, and the error is E0207. The label points at `A` in `impl<F, A>`
and calls it an "unconstrained type parameter". The message lists the three
places where a type parameter of an impl may be pinned down: "the impl trait,
self type, or predicates". `A` appears in none of the first two (the trait is
plain `Handler`, the self type is `F`), and the predicate `F: Fn(A) -> String`
does not count either, because `A` is an *input* of the `Fn` trait, not an
associated type that `F` determines.

Why is the compiler so strict? Because an impl must define one thing. Suppose a
type `F` implemented `Fn(A)` for two different types `A`. Then this impl would
define `Handler::call` for `F` twice, once per `A`, and a call to
`f.call(&msg)` would have no way to choose. Can a type really implement
`Fn(A)` for two `A`s? More easily than you might think: a function
`fn first_word(s: &str) -> &str` implements `Fn(&'a str)` for *every* lifetime
`'a`, and `&'x str` and `&'y str` are different types. On nightly Rust, where
the `Fn` traits can be implemented by hand, a type can even implement `Fn(u8)`
and `Fn(u16)` (Chapter 6 shows a type that implements them for two different
argument lists). So "the type
`A` such that `F: Fn(A)`" is not a function of `F`, and an impl cannot assume it
is.

The fix is to move `A` where the impl header can see it: into the trait. The
trait gains a type parameter `T`, and the impl for one-argument functions says
`T` is the argument type (`code/examples/ch07_step2_one_arity.rs`):

```rust
/// A function that the bot can call. `T` is the type of its argument.
pub trait Handler<T> {
    fn call(&self, msg: &Message) -> String;
}

impl<F, A> Handler<A> for F
where
    F: Fn(A) -> String,
    A: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg))
    }
}
```

Now `A` appears in `Handler<A>`, the impl trait, and E0207 is gone. A generic
`dispatch` calls any handler:

```rust
/// Call any handler. The caller never says what `T` is.
fn dispatch<T, H: Handler<T>>(handler: H, msg: &Message) -> String {
    handler.call(msg)
}
```

```rust
println!("{}", dispatch(greet, &msg));
println!("{}", dispatch(shout, &msg));
println!("{}", dispatch(|Text(t): Text| t.len().to_string(), &msg));
```

```text
hello, ada
HI THERE
8
```

Notice what the callers do *not* write. Nobody says `dispatch::<User, _>`. When
the compiler checks `dispatch(greet, &msg)`, it must prove
`fn(User) -> String {greet}: Handler<?T>` for some type `?T` it does not know
yet. It looks for an impl of `Handler` whose self type can be `greet`'s type,
finds ours, and checks its bound `F: Fn(A) -> String`. The only way the bound
can hold for `greet` is `A = User`, so `?T = User`. The closure in the third
call gets `?T = Text` the same way.

This type parameter, which the user never writes and which the compiler
computes from the function's signature, is what this book calls the *tag*. It
carries no data, appears in no method signature, and is never stored anywhere.
So far its only job has been to make the impl legal. In the next step it gets
its second job.

## Step 3: a second arity

Two-argument handlers need a second impl. The tag of a two-argument handler is
naturally the pair of its argument types, so we write it next to the first one
(`code/examples/ch07_step3_two_arities.rs`):

```rust
impl<F, A> Handler<A> for F
where
    F: Fn(A) -> String,
    A: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg))
    }
}

impl<F, A, B> Handler<(A, B)> for F
where
    F: Fn(A, B) -> String,
    A: FromMessage,
    B: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg), B::from_message(msg))
    }
}
```

Chapter 6 warned that two blanket impls of one trait for the same `F` can
overlap. Do these? Predict before you look.

```text
hello, ada
ada said: hi there
```

They compile, and both kinds of handler work. It is worth understanding why,
because the reason is about to go away. The overlap check asks: is there any
type `F` and any tag for which *both* impls could apply? The two heads are
`Handler<A> for F` and `Handler<(A, B)> for F`, and they can match the same
trait reference: take the first impl's `A` to be a pair `(X, Y)`. For that
choice, the first impl would also need `(X, Y): FromMessage`. And here the
compiler can say no. `FromMessage` is our trait, there is no impl of it for
tuples, and the orphan rules guarantee that no other crate can add one (another
crate may implement our trait only for its own types, and a tuple belongs to no
crate). So the compiler concludes that the first impl never applies to a pair,
and the two impls never overlap. This is *negative reasoning*: a proof that an
impl does *not* exist. Chapter 6 explains when the compiler is allowed to rely
on it.

### A reasonable change breaks it

Now we want a natural feature: a pair of extractors should itself be an
extractor, so that a handler can receive related values grouped together
(`code/compile_fail/ch07_step3_overlap.rs`):

```rust
/// Two extractors side by side are an extractor.
impl<A: FromMessage, B: FromMessage> FromMessage for (A, B) {
    fn from_message(msg: &Message) -> Self {
        (A::from_message(msg), B::from_message(msg))
    }
}
```

Nothing about the handler impls changed. Does it still compile?

```text
error[E0119]: conflicting implementations of trait `Handler<(_, _)>`
  --> compile_fail/ch07_step3_overlap.rs:35:1
   |
25 | / impl<F, A> Handler<A> for F
26 | | where
27 | |     F: Fn(A) -> String,
28 | |     A: FromMessage,
   | |___________________- first implementation here
...
35 | / impl<F, A, B> Handler<(A, B)> for F
36 | | where
37 | |     F: Fn(A, B) -> String,
38 | |     A: FromMessage,
39 | |     B: FromMessage,
   | |___________________^ conflicting implementation
```

It does not. Read the diagnostic from the top. The message says "conflicting
implementations of trait `Handler<(_, _)>`": the compiler found a tag, some pair
of types, for which both impls apply. The label "first implementation here"
points at the one-argument impl, and "conflicting implementation" at the
two-argument impl. The proof of the previous section depended on "no tuple is a
`FromMessage`", and we just made every pair of extractors a `FromMessage`. Now a
type `F` that implemented both `Fn((X, Y))` and `Fn(X, Y)` would have two
`Handler<(X, Y)>` impls, and the compiler cannot rule such a type out.

The lesson is not about tuple extractors. It is that our two impls were kept
apart by a fact about *another trait*, and any later impl of that trait could
change the fact. A framework is a library that other people extend; we want the
arities to stay apart no matter what anyone implements.

### Tags that cannot collide

The fix is to choose tags whose *shapes* differ, so that no substitution can
make them equal. Use a tuple for every arity, including the one-element tuple
`(A,)` (the trailing comma is what makes it a tuple and not a parenthesized
type) (`code/examples/ch07_step3_tags.rs`):

```rust
impl<F, A> Handler<(A,)> for F
where
    F: Fn(A) -> String,
    A: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg))
    }
}

impl<F, A, B> Handler<(A, B)> for F
where
    F: Fn(A, B) -> String,
    A: FromMessage,
    B: FromMessage,
{
    fn call(&self, msg: &Message) -> String {
        self(A::from_message(msg), B::from_message(msg))
    }
}
```

A one-element tuple and a two-element tuple never unify, whatever `A` and `B`
are. The overlap check stops at the heads and never needs to ask anything about
`FromMessage`. The tuple extractor is back in this program, and a handler can
now take a pair as one argument:

```rust
fn quote(User(name): User, Text(text): Text) -> String {
    format!("{name} said: {text}")
}

/// One argument, which happens to be a pair.
fn quote_pair((User(name), Text(text)): (User, Text)) -> String {
    format!("{name} said: {text}")
}
```

```text
ada said: hi there
ada said: hi there
```

`quote` takes two arguments and is matched by the two-argument impl with tag
`(User, Text)`. `quote_pair` takes one argument, which is a pair, and is
matched by the one-argument impl with tag `((User, Text),)`. Two different
functions, two different tags, no ambiguity.

This is the second job of the tag: it keeps the impls for different arities
apart, *syntactically*. Actix Web uses exactly these tags (in actix-web 4.24.2,
`src/handler.rs`, the macro `factory_tuple!` implements `Handler<(A,)>`,
`Handler<(A, B)>` and so on). Axum's arity-zero impl uses the tag `((),)`, a
one-element tuple, so that it can never collide with its other tags, which all
have at least two elements (Chapter 8 explains the extra one).

## Step 4: every arity from a macro

Two impls work; we want seven, for zero to six arguments, and they differ only
in the number of type parameters. That is what declarative macros are for
(`code/examples/ch07_step4_macro.rs`):

```rust
macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, $($A),*> Handler<($($A,)*)> for F
        where
            F: Fn($($A),*) -> String,
            $($A: FromMessage,)*
        {
            fn call(&self, msg: &Message) -> String {
                $(let $A = $A::from_message(msg);)*
                self($($A),*)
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
```

Read the macro as a template. `$($A:ident),*` matches a comma-separated list of
identifiers, and every `$( ... )*` in the body repeats its contents once per
identifier. For `impl_handler!(A1, A2)` the header becomes
`impl<F, A1, A2> Handler<(A1, A2,)> for F` (a trailing comma inside a tuple type
changes nothing), the bounds become `F: Fn(A1, A2) -> String` plus one
`FromMessage` bound per argument, and the body becomes:

```rust
let A1 = A1::from_message(msg);
let A2 = A2::from_message(msg);
self(A1, A2)
```

That reuses each type parameter's name as a variable name. It is legal because
types and values live in different namespaces, and it saves the macro from
inventing a second list of names. The `#[allow(non_snake_case)]` silences the
warning about a variable called `A1`; `unused_variables` is for the zero-arity
impl, whose body never uses `msg`. The empty invocation `impl_handler!()`
produces the impl for zero arguments, with the tag `()`.

The handlers can now have any arity from zero to six:

```rust
fn ping() -> String {
    "pong".to_string()
}

fn greet(User(name): User) -> String {
    format!("hello, {name}")
}

fn quote(User(name): User, Text(text): Text) -> String {
    format!("{name} said: {text}")
}

fn report(Channel(c): Channel, User(u): User, Text(t): Text) -> String {
    format!("#{c} <{u}> {t}")
}
```

```text
pong
hello, ada
ada said: hi there
#general <ada> hi there
```

Six is an arbitrary cap. Axum stops at 16 (in axum 0.8.9, the macro
`all_the_tuples!` in `src/macros.rs` lists arities 1 to 16, and the zero-arity
impl is written separately), and so does Bevy for systems (bevy_ecs 0.20.1,
`src/system/function_system.rs`: `all_tuples!(impl_system_function, 0, 16, F)`).
Chapter 13 shows other ways to generate the impls, and Chapter 15 a way to have
no cap at all.

### Watching the compiler choose

The tag is invisible in the code, but we can make the compiler show it. The
function below has a type parameter `T` that its arguments do not mention, so
the compiler must infer `T` from the bound `H: Handler<T>`, and the function
returns that type's name (`code/examples/ch07_inferred_tags.rs`):

```rust
/// The tag the compiler infers when `handler` is used as a `Handler<T>`.
fn tag_of<T, H: Handler<T>>(_handler: &H) -> &'static str {
    type_name::<T>()
}
```

```rust
println!("ping        {}", tag_of(&ping));
println!("greet       {}", tag_of(&greet));
println!("quote       {}", tag_of(&quote));
println!("quote_pair  {}", tag_of(&quote_pair));
println!(
    "closure     {}",
    tag_of(&|Text(t): Text, User(u): User| t + &u)
);
```

Before you run it, write down the five tags you expect.

```text
ping        ()
greet       (ch07_inferred_tags::User,)
quote       (ch07_inferred_tags::User, ch07_inferred_tags::Text)
quote_pair  ((ch07_inferred_tags::User, ch07_inferred_tags::Text),)
closure     (ch07_inferred_tags::Text, ch07_inferred_tags::User)
```

The names include the crate name (`ch07_inferred_tags`) because `type_name`
prints full paths. Its exact format is not guaranteed by Rust and could change
between compiler versions; it is reliable enough for a lesson with a pinned
compiler. Read the lines one by one: `ping` takes nothing, so its tag is the
empty tuple. `greet` takes one `User`, so its tag is the one-element tuple
`(User,)`. `quote` and `quote_pair` have the tags we predicted in step 3. The
closure takes a `Text` and then a `User`, in that order, and the tag records the
order.

![How the compiler solves `roll: Handler<?T>`. Only the impl for two arguments matches `roll`'s signature; it fixes the tag and leaves three sub-goals, which all hold.](../images/ch07-solver.svg)

The figure jumps ahead a little: it shows the search the compiler performs for
the `roll` handler of the next step, against the impls as they stand at the end
of step 6. It is asked to prove `roll: Handler<?T>`. It considers every impl
of `Handler`: the impls for zero, one and three to six arguments need a
function of another arity, and fail at once. The impl for two arguments
matches, and matching it *computes* `?T = (Arg<u32>, Arg<u32>)`. What remains
are the impl's other bounds, which become new goals to prove. When they all
hold, the call compiles. Because exactly one impl could apply, the compiler
could infer the tag: this is the *inference by unique candidate* of Chapter 6,
and Chapter 16 explains what happens when there are two.

## Step 5: extraction that can fail, results that convert

Real extractors fail. A command argument can be missing or malformed; a command
may be reserved for admins. When an extractor fails, the handler should not run
at all, and the user should get an explanation. And handlers should not all have
to return `String`: some have nothing to say.

Three changes do it. First, a reply type and conversions into it
(`code/examples/ch07_step5_fallible.rs`):

```rust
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
```

Second, extraction returns a `Result`, and its error is a `Reply`: if an
extractor fails, *its* reply is the answer to the message. The context becomes
`&mut Message`, for a reason we will see in a moment:

```rust
pub struct Message {
    pub user: String,
    pub text: String,
    /// How many arguments (words after the command) extractors have consumed.
    pub consumed: usize,
}
```

```rust
/// A value that can be built from a message, or a reply explaining why not.
pub trait FromMessage: Sized {
    fn from_message(msg: &mut Message) -> Result<Self, Reply>;
}
```

Now an extractor can parse the arguments of a command. `Arg<T>` reads the next
word after the command and parses it as a `T`; `Arg<u32>` reads a number:

```rust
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
```

`Arg` *consumes* an argument: it moves the message's cursor forward, so that the
next `Arg` reads the next word. That is why the context is now `&mut Message`,
and it means that the order of a handler's parameters is the order in which
they are extracted. Extractors can also hold no data at all. A *guard* exists
only to stop the handler:

```rust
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
```

Third, the macro extracts the arguments one by one and returns the first
failure, and converts whatever the handler returns into a `Reply`:

```rust
macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, R, $($A),*> Handler<($($A,)*)> for F
        where
            F: Fn($($A),*) -> R,
            R: Into<Reply>,
            $($A: FromMessage,)*
        {
            fn call(&self, msg: &mut Message) -> Reply {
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
```

The new type parameter `R` is the handler's return type, constrained by
`R: Into<Reply>`, and it is pinned down by `F: Fn(...) -> R`: unlike argument
types, the output of `Fn` *is* an associated type (`Fn` returns `FnOnce::Output`),
so it does not need to be part of the tag. Here are some handlers:

```rust
fn roll(Arg(count): Arg<u32>, Arg(sides): Arg<u32>) -> String {
    format!("{count}d{sides}: between {count} and {}", count * sides)
}

fn shutdown(_: Admin, User(name): User) -> &'static str {
    println!("  (shutting down, as {name} asked)");
    "bye"
}

fn quiet() {}
```

And six messages. What does each one print? Pay attention to the second and
third.

```rust
println!("{}", dispatch(roll, &mut message("bob", "!roll 2 6")));
println!("{}", dispatch(roll, &mut message("bob", "!roll 2")));
println!("{}", dispatch(roll, &mut message("bob", "!roll two 6")));
println!("{}", dispatch(shutdown, &mut message("bob", "!shutdown")));
println!("{}", dispatch(shutdown, &mut message("ada", "!shutdown")));
println!("{}", dispatch(quiet, &mut message("ada", "!quiet")));
```

```text
say: 2d6: between 2 and 12
error: missing argument 2
error: cannot read "two" as argument 1
error: only admins can do that
  (shutting down, as ada asked)
say: bye
(nothing)
```

`!roll 2` fails in the second `Arg`: the first one consumed the `2`, and there
is nothing left. `!roll two 6` fails in the *first* `Arg`, and the second one
never runs: the early `return` in the macro stops at the first failure. Bob's
`!shutdown` stops at the `Admin` guard, so the handler's `println!` never runs;
Ada's goes through. `quiet` returns `()`, which converts into `Reply::Nothing`.

Axum calls the error of an extractor a *rejection*, and handles it exactly like
this: the first rejection becomes the response, and the handler never runs
(Chapter 8). Chapter 17 looks at what this ordering of effects means in general.

## Step 6: erasure

The bot must keep its handlers somewhere, by command name, and look them up
when a message arrives. Every handler has its own type: two function items
never have the same type (Chapter 5), and every closure has a type of its own.
A `BTreeMap<String, H>` holds values of one type `H`, so we need to turn every
handler into a value of one common type. That is *erasure*: forgetting a value's
precise type and keeping only what we need to do with it. What we need is "call
it with a message, get a reply", which is the trait object
`dyn Fn(&mut Message) -> Reply`.

### `Fn` or `FnOnce`?

Before we erase, one more requirement. A message-of-the-day command should be
as simple as a closure that hands out a string. With the trait as it stands
(handlers are `Fn`), predict whether this compiles
(`code/compile_fail/ch07_step6_fn_once.rs`):

```rust
pub fn caller(msg: &Message) -> String {
    let motd = String::from("welcome to #general");
    dispatch(move || motd, msg)
}
```

```text
error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce`
  --> compile_fail/ch07_step6_fn_once.rs:29:14
   |
29 |     dispatch(move || motd, msg)
   |     -------- ^^^^^^^-----
   |     |        |       |
   |     |        |       closure is `FnOnce` because it moves the variable `motd` out of its environment
   |     |        this closure implements `FnOnce`, not `Fn`
   |     |        the requirement to implement `Fn` derives from here
   |     required by a bound introduced by this call
   |
note: required for `{closure@compile_fail/ch07_step6_fn_once.rs:29:14: 29:21}` to implement `Handler<()>`
  --> compile_fail/ch07_step6_fn_once.rs:13:9
   |
13 | impl<F> Handler<()> for F
   |         ^^^^^^^^^^^     ^
14 | where
15 |     F: Fn() -> String,
   |        -------------- unsatisfied trait bound introduced here
note: required by a bound in `dispatch`
  --> compile_fail/ch07_step6_fn_once.rs:22:23
   |
22 | pub fn dispatch<T, H: Handler<T>>(handler: H, msg: &Message) -> String {
   |                       ^^^^^^^^^^ required by this bound in `dispatch`
```

The error is E0525, and its labels tell the whole story. Under the closure:
"this closure implements `FnOnce`, not `Fn`", and under `motd` inside it:
"closure is `FnOnce` because it moves the variable `motd` out of its
environment". Returning a captured `String` by value gives it away, so the
closure can run only once. The third label under the closure, "the requirement
to implement `Fn` derives from here", marks it as the argument the requirement
applies to; the label under `dispatch` says that the requirement comes from a
bound of the function being called, and the two notes follow the chain:
`dispatch` requires `Handler<T>`, and our impl requires `F: Fn() -> String`.

We could tell people to write `move || motd.clone()`. Axum chose differently,
and so will we: a handler only needs to be `FnOnce`, which every closure is, and
`Clone`, so that the framework can make a fresh copy for every call and consume
the copy. Cloning a function item costs nothing (it has no data); cloning a
closure clones what it captured, which is cheap for small values and can be made
cheap for large ones with an `Arc`. The trait now takes `self` by value
(`code/examples/ch07_step6_registry.rs`):

```rust
/// A command handler. `T` is the tag; `Clone + 'static` let the bot store it.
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
```

`Clone + 'static` became supertraits of `Handler`: every handler can be cloned
and contains no borrows, so it can be stored for as long as the bot lives.

### The registry

With that, erasure takes one line:

```rust
/// A handler with its type and its tag erased.
type BoxedHandler = Box<dyn Fn(&mut Message) -> Reply>;

#[derive(Default)]
pub struct Bot {
    commands: BTreeMap<String, BoxedHandler>,
}

impl Bot {
    /// Register `handler` for `!name`. This is the last place where `T` and
    /// `H` are known; the boxed closure keeps the handler but not its tag.
    pub fn command<T, H: Handler<T>>(mut self, name: &str, handler: H) -> Bot {
        let erased: BoxedHandler = Box::new(move |msg| handler.clone().call(msg));
        self.commands.insert(name.to_string(), erased);
        self
    }

    /// Answer one message: find its command and run the handler.
    pub fn handle(&self, user: &str, text: &str) -> Reply {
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
        };
        match self.commands.get(command) {
            Some(handler) => handler(&mut msg),
            None => Reply::Error(format!("unknown command !{command}")),
        }
    }
}
```

`command` is generic over the handler type `H` and its tag `T`. Inside it, both
are known, and the compiler checks `H: Handler<T>`. The closure
`move |msg| handler.clone().call(msg)` captures the handler; its own type is
some anonymous closure type, but it implements `Fn(&mut Message) -> Reply` (it
only *clones* its capture), so it coerces to `BoxedHandler`. After that line,
nothing in the map mentions `H` or `T`: all the handlers have the same type, the
box. This is the last moment the tag exists. It was needed to find the right
impl, the impl produced the right calling code, and the calling code is now
inside the boxed closure.

Here is the bot from the beginning of the chapter, and a conversation with it:

```rust
let motd = String::from("welcome to #general");
let bot = Bot::default()
    .command("ping", ping)
    .command("roll", roll)
    .command("shutdown", shutdown)
    .command("motd", move || motd)
    .command("whoami", |User(name): User| format!("you are {name}"));
```

```rust
let conversation = [
    ("bob", "!ping"),
    ("bob", "!roll 3 6"),
    ("bob", "!roll 3"),
    ("bob", "!motd"),
    ("bob", "!motd"),
    ("bob", "!whoami"),
    ("bob", "!shutdown"),
    ("bob", "!dance"),
    ("bob", "just chatting"),
];
for (user, text) in conversation {
    println!("{user}> {text:<14} {}", bot.handle(user, text));
}
```

```text
bob> !ping          say: pong
bob> !roll 3 6      say: 3d6: between 3 and 18
bob> !roll 3        error: missing argument 2
bob> !motd          say: welcome to #general
bob> !motd          say: welcome to #general
bob> !whoami        say: you are bob
bob> !shutdown      error: only admins can do that
bob> !dance         error: unknown command !dance
bob> just chatting  (nothing)
```

`!motd` works twice: each call consumes a fresh clone of the closure, and so a
fresh clone of the string. The unknown command and the plain chat line never
reach a handler.

> [!NOTE]
> Our `command` does not require `T: 'static`, and the program compiles: the
> boxed closure captures the handler but no value whose type mentions the tag.
> Axum's `get` does require `T: 'static`, because axum keeps a value whose type
> does mention it. Exercise 6 reproduces that requirement, and Chapter 8 shows
> where axum needs it.

![The four stages of the pattern: a function, its argument types read through a bound, the blanket impl for its arity chosen by the tag, and erasure into one common type.](../images/ch07-pipeline.svg)

## Step 7: shared state

Some commands need data that outlives a single message: a list of quotes, a
counter, a configuration. The handlers cannot borrow it (they are `'static`),
and they cannot capture it one by one if it must be shared between commands.
So the bot will keep shared values and an extractor will hand them out.

The bot stores at most one value per type, in a small map keyed by `TypeId`,
and every message carries a reference-counted pointer to it
(`code/examples/ch07_step7_state.rs`):

```rust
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
```

The extractor `Data<T>` clones the shared value of type `T`. To share something
mutable, share an `Rc<RefCell<..>>`: the clone is another pointer to the same
data. `Rest` collects the words that the `Arg`s have not consumed:

```rust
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
```

The bot gains a field and a method, `share`. `command` is unchanged, and
`handle` gives way to `build`, which moves the shared values into an `Rc` and
returns a closure that answers messages (see the full program):

```rust
#[derive(Default)]
pub struct Bot {
    commands: BTreeMap<String, BoxedHandler>,
    shared: Shared,
}
```

```rust
/// Share `value` with every handler (one value per type).
pub fn share<T: 'static>(mut self, value: T) -> Bot {
    self.shared.insert(value);
    self
}
```

```rust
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
```

```rust
let bot = Bot::default()
    .share(Quotes::default())
    .share("[bot]")
    .command("remember", remember)
    .command("quote", quote)
    .command("say", prefix)
    .command("count", |Data(n): Data<u64>| n.to_string())
    .build();
```

```text
ada> !remember premature optimization is the root of all evil
     say: remembered quote #1
bob> !remember talk is cheap
     say: remembered quote #2
bob> !quote 2
     say: #2: talk is cheap (bob)
ada> !quote 1
     say: #1: premature optimization is the root of all evil (ada)
ada> !quote 3
     say: no quote #3
bob> !say hello everyone
     say: [bot] hello everyone
bob> !count
     error: no shared u64
```

`!remember` and `!quote` share the list. `!say` gets the shared prefix. The last
line is worth a second look: `!count` asks for a shared `u64`, nobody shared
one, and we only find out *when the command runs*. The type system accepted the
handler, because `Data<u64>` is an extractor like any other. Axum's
`Extension<T>` behaves the same way: a missing extension is a rejection at run
time (in axum 0.8.9, `src/extract/rejection.rs`, `MissingExtension`, with status
500). Axum's `State<T>` instead makes the state's type part of the router's
type, so that a handler asking for state the router does not have is a compile
error; Chapter 8 shows how.

That is the whole framework: about 180 lines of code, no dependencies, and every
handler signature you can build from five extractors and up to six arguments.

## When a handler is rejected

A framework like this is pleasant when it works and puzzling when it does not.
The three programs below each pass `dispatch` a handler that does not fit, and the
compiler's messages are worth learning to read now, because axum and Bevy
produce the same ones. Each program contains a compact copy of the framework,
with impls for zero to three arguments.

### An argument that is not an extractor

`u32` is not an extractor; `Arg<u32>` is
(`code/compile_fail/ch07_not_an_extractor.rs`):

```rust
fn roll(sides: u32) -> String {
    format!("rolling a d{sides}")
}

pub fn caller(msg: &mut Message) -> Reply {
    dispatch(roll, msg)
}
```

```text
error[E0277]: the trait bound `fn(u32) -> String {roll}: Handler<_>` is not satisfied
  --> compile_fail/ch07_not_an_extractor.rs:72:14
   |
72 |     dispatch(roll, msg)
   |     -------- ^^^^ the trait `Handler<_>` is not implemented for fn item `fn(u32) -> String {roll}`
   |     |
   |     required by a bound introduced by this call
   |
note: required by a bound in `dispatch`
  --> compile_fail/ch07_not_an_extractor.rs:62:23
   |
62 | pub fn dispatch<T, H: Handler<T>>(handler: H, msg: &mut Message) -> Reply {
   |                       ^^^^^^^^^^ required by this bound in `dispatch`
```

The message is "the trait bound `fn(u32) -> String {roll}: Handler<_>` is not
satisfied". The type in backticks is the type of the function item `roll`:
`fn(u32) -> String` is its signature and `{roll}` its name. The `_` in
`Handler<_>` is the tag: the compiler could not find one. The `^^^^` label under
`roll` repeats this; the `--------` label under `dispatch` says that the
requirement comes from a bound of the function being called; and the note shows
that bound, `H: Handler<T>`.

What the diagnostic does not say is *which* argument is wrong, or why. From the
compiler's point of view there is no "right impl with one bad argument": it
tried every impl of `Handler`, none of them applied, and it reports the goal it
could not prove. For a handler with five arguments, finding the bad one is up to
you. Chapter 18 shows how to make the compiler check one argument at a time.

### Too many arguments

Every argument of this handler is an extractor, but there are four of them, and
this copy of the framework stops at three
(`code/compile_fail/ch07_too_many_arguments.rs`):

```rust
fn four(Text(a): Text, Text(b): Text, Text(c): Text, Text(d): Text) -> String {
    format!("{a}{b}{c}{d}")
}

pub fn caller(msg: &mut Message) -> Reply {
    dispatch(four, msg)
}
```

```text
error[E0277]: the trait bound `fn(Text, Text, Text, Text) -> String {four}: Handler<_>` is not satisfied
  --> compile_fail/ch07_too_many_arguments.rs:72:14
   |
72 |     dispatch(four, msg)
   |     -------- ^^^^ the trait `Handler<_>` is not implemented for fn item `fn(Text, Text, Text, Text) -> String {four}`
   |     |
   |     required by a bound introduced by this call
   |
note: required by a bound in `dispatch`
  --> compile_fail/ch07_too_many_arguments.rs:62:23
   |
62 | pub fn dispatch<T, H: Handler<T>>(handler: H, msg: &mut Message) -> Reply {
   |                       ^^^^^^^^^^ required by this bound in `dispatch`
```

Compare it with the previous one: it is the same message, word for word, with a
different function type. The arity cap and a bad argument look identical. When
you see this error with a long handler, count its arguments.

### A handler that is not `Clone`

This closure captures a value whose type is not `Clone`
(`code/compile_fail/ch07_not_clone.rs`):

```rust
pub struct Greeting(String);

impl Greeting {
    fn greet(&self, name: &str) -> String {
        format!("{} {name}", self.0)
    }
}

pub fn caller(msg: &mut Message) -> Reply {
    let greeting = Greeting(String::from("hello"));
    dispatch(move |Text(t): Text| greeting.greet(&t), msg)
}
```

```text
error[E0277]: the trait bound `Greeting: Clone` is not satisfied in `{closure@compile_fail/ch07_not_clone.rs:77:14: 77:34}`
  --> compile_fail/ch07_not_clone.rs:77:14
   |
35 | macro_rules! impl_handler {
...
77 |     dispatch(move |Text(t): Text| greeting.greet(&t), msg)
   |     -------- --------------------^^^^^^^^^^^^^^^^^^^
   |     |        |
   |     |        within `{closure@compile_fail/ch07_not_clone.rs:77:14: 77:34}`, the trait `Clone` is not implemented for `Greeting`
   |     |        within this `{closure@compile_fail/ch07_not_clone.rs:77:14: 77:34}`
   |     required by a bound introduced by this call
   |
note: required because `greeting` is used within this closure
  --> compile_fail/ch07_not_clone.rs:77:35
   |
77 |     dispatch(move |Text(t): Text| greeting.greet(&t), msg)
   |                                   ^^^^^^^^
note: required for `{closure@compile_fail/ch07_not_clone.rs:77:14: 77:34}` to implement `Handler<(Text,)>`
  --> compile_fail/ch07_not_clone.rs:38:29
   |
38 |         impl<F, R, $($A),*> Handler<($($A,)*)> for F
   |                             ^^^^^^^^^^^^^^^^^^     ^
39 |         where
40 |             F: FnOnce($($A),*) -> R + Clone + 'static,
   |                                       ----- unsatisfied trait bound introduced here
...
58 | impl_handler!(A1);
   | ----------------- in this macro invocation
note: required by a bound in `dispatch`
  --> compile_fail/ch07_not_clone.rs:62:23
   |
62 | pub fn dispatch<T, H: Handler<T>>(handler: H, msg: &mut Message) -> Reply {
   |                       ^^^^^^^^^^ required by this bound in `dispatch`
help: consider annotating `Greeting` with `#[derive(Clone)]`
   |
67 + #[derive(Clone)]
68 | pub struct Greeting(String);
   |
```

This time the compiler is much more specific. The message names the failing
bound: "`Greeting: Clone` is not satisfied in `{closure@...}`". (The unlabeled
line 35 above the call is the first line of our `impl_handler!` macro, in which
that bound was written.) A closure is `Clone` exactly when everything it
captures is, so the closure is not `Clone` because `Greeting` is not; the first
note names the culprit, "`greeting` is used within this closure", and points at
that use in the closure's body (compilers before 1.100 pointed at the whole
closure instead). The second note is the interesting one: "required for
`{closure@...}` to implement `Handler<(Text,)>`". The tag is no longer `_`. The
closure takes one argument, which rules out every impl but the one for one
argument, and that impl's other bounds hold. Its `Clone` bound cannot be
decided yet: the compiler works out what a closure captures only after it has
checked the whole body of `caller`. So that impl is the only candidate left; the
compiler commits to it, which fixes the tag, and finds the failing bound when it
finally checks `Clone`. That is why it can single out `Clone`, and even point
into our macro at the line that introduced it. The final `help` suggests the
obvious fix. The other fix, when the captured value cannot or should not be
cloned, is to capture an `Arc` of it.

rustc does not always manage to pick one impl and one failing bound. In the
first two programs every impl failed while the compiler was still choosing, so
it could only report the goal; when it can pick one, as here, the diagnostic is
excellent.
Chapter 18 shows how library authors help it with
`#[diagnostic::on_unimplemented]` and `#[diagnostic::do_not_recommend]`.

## The pattern, stated

We built a framework; now we can name its parts. The *tuple-dispatch pattern*
has five:

1. **A context**: the value all arguments come from (here `Message`).
2. **An extractor trait**: a way to build a value from the context, which may
   fail, and whose error is already the output of the whole call
   (`FromMessage`, returning `Result<Self, Reply>`).
3. **A handler trait with a tag**: `Handler<T>`, where `T` is inferred from the
   handler's signature and appears in no method.
4. **One blanket impl per arity**, generated by a macro, each saying: a function
   (or closure) whose arguments are all extractors and whose result converts
   into the output is a handler, with the tuple of its argument types as its
   tag.
5. **Erasure at registration**: the generic method that accepts handlers is the
   last place where the handler's type and tag are known; it turns the handler
   into a value of one common type.

The impls of step 6 can be written as one rule per arity. Read it as "if
everything above the line holds, what is below the line holds":

```text
F: FnOnce(A1, …, An) → R        A1: FromMessage  …  An: FromMessage
R: Into<Reply>                  F: Clone + 'static
──────────────────────────────────────────────────────────────────── (0 ≤ n ≤ 6)
F: Handler<(A1, …, An)>
```

The compiler uses such rules backwards, from the bottom up, as the solver figure
showed: given a goal `roll: Handler<?T>`, it looks for the rules whose
conclusion can match, reads `n` and the `Ai` off `roll`'s signature, fills in
`?T`, and turns the premises into new goals. Chapter 16 takes this reading
seriously and shows that the trait system is, quite literally, a small logic
programming language.

## How libraries choose the tag

Every framework in this book has the same five parts. They differ mostly in
the context, the extractor traits, and the shape of the tag. The tag must keep
the arities apart, and it can carry more information when the framework needs
it:

| Library | Handler trait | Tag for a handler of `(A, B)` | Chapter |
|---|---|---|---|
| this chapter | `Handler<T>` | `(A, B)` | 7 |
| axum 0.8.9 | `Handler<T, S>` | `(M, A, B)`, where `M` says how `B` is extracted | 8 |
| Actix Web 4.24.2 | `Handler<Args>` | `(A, B)` | 9 |
| Bevy 0.20.1 | `SystemParamFunction<Marker>` | `fn(A, B) -> Out` | 11 |
| the curried variant | `Curried<M>` | a nested chain, one link per argument | 15 |

Axum adds a *marker* `M` to its tags because its last argument can be extracted
in two different ways; Chapter 8 explains why that needs a type of its own.
Bevy uses a function-pointer type as the tag (exercise 4 shows that it keeps the
arities apart just as well), and Chapter 11 explains what else it gets from it.
Chapter 15 removes the arity cap by giving up tuples altogether.

## Common confusions

- **"The tag is stored somewhere."** It is not. `T` in `Handler<T>` is a type
  parameter of the trait; the impls never create a value of it, and erasure
  forgets it. It exists only while the compiler checks the call to `command`.
- **"Users have to write the tag."** They never do. A generic method like
  `command<T, H: Handler<T>>` leaves `T` to inference, and the bound determines
  it. If you find yourself writing a turbofish to name a tag, something is
  ambiguous (Chapter 16).
- **"Parameter order does not matter."** With extractors that consume part of
  the context, like `Arg`, it does: arguments are extracted left to right, and
  the first failure ends the call.
- **"A handler that takes a pair is the same as one that takes two
  arguments."** They are different functions with different tags, `((A, B),)`
  and `(A, B)`, matched by different impls.
- **"Calling `.call` on a function item is fine."** It works, but the compiler
  warns that the unstable `call` method of the `Fn` traits may one day take its
  place. Call `Handler::call(&f, msg)`, or go through a generic function as
  `dispatch` does (`code/compile_fail/ch07_call_name_collision.rs` turns the
  warning into an error to show it).
- **"The closure captures the whole struct."** Since edition 2021, a closure
  captures only the parts of a variable it uses. A closure that uses
  `greeting.0` captures that `String`, which is `Clone`, and is `Clone` itself;
  the closure in `ch07_not_clone.rs` calls a method on `greeting`, so it
  captures the whole value.

## Summary

- A framework that accepts "any function whose arguments it can supply" has a
  context, an extractor trait, a handler trait with a tag, one blanket impl per
  arity, and an erasure step.
- An impl may not have a type parameter that its header does not determine
  (E0207). The argument types of a function are not determined by its type, so
  they must appear in the trait: that parameter is the tag.
- The compiler infers the tag from the handler's signature, because only one
  impl can apply. You can print it with a helper like `tag_of`.
- Two blanket impls whose tags can unify are kept apart only by facts about
  other traits, and a later impl can break them (E0119). Tags of different
  shapes, such as tuples of different lengths, are apart by construction.
- A macro writes the impls for every arity; the cap is a choice (16 in axum and
  Bevy).
- Fallible extraction returns the output type as its error, and the first
  failure short-circuits the call. Results convert into one output type.
- Handlers taken as `FnOnce + Clone + 'static` can be cloned and consumed once
  per call, which accepts the most closures. Erasure into a boxed closure
  happens at registration, the last place where the handler's type and tag are
  known.
- When no impl applies, the compiler reports the unproved goal
  (`F: Handler<_>`); when it can single out one impl, it reports the failing
  bound.

## Exercises

1. Write an extractor `Mention` that yields the first word of the message that
   starts with `@` (without the `@`), and fails with an error reply when there
   is none. Use it in a `!poke` command that answers "ada pokes bob".
   *Hint:* `split_whitespace`, `find_map` and `strip_prefix` do most of the
   work; the shared framework of the solutions is in `code/examples/ch07_bot/`.
2. Predict the tags of these three handlers of the finished bot, then check
   with `tag_of`: the closure `|User(u): User, Arg(n): Arg<u8>| ...`, a
   function `remember(User, Rest, Data<u32>)`, and the closure `|| "hi"`.
   *Hint:* the tag is the tuple of the argument types, in order, and the return
   type is not part of it.
3. Instead of seven invocations of `impl_handler!`, write a macro `impl_all!`
   that generates the impls for zero to eight arguments from one invocation,
   `impl_all!([] A1 A2 A3 A4 A5 A6 A7 A8)`.
   *Hint:* a recursive `macro_rules!` with two rules: one for an empty list of
   remaining names, and one that emits an impl for the names done so far and
   moves the next name into that list.
4. Replace the tuple tags with Bevy-style tags: implement `Handler<fn(A1, A2)>`
   instead of `Handler<(A1, A2)>`, keeping the tuple extractor. Does it compile?
   What are the tags of `quote` and `quote_pair` now?
   *Hint:* `fn(X)` and `fn(X, Y)` are function-pointer types with different
   numbers of parameters.
5. Let handlers return `Result<T, String>`, where `Ok` is replied as usual and
   `Err` becomes an error reply. Write a `!div a b` command that refuses to
   divide by zero.
   *Hint:* one more `From` impl for `Reply`; it does not overlap the others.
6. Our `command` has no `T: 'static`, but axum's `get` does. Write a function
   `erase<T, H: Handler<T>>(handler: H) -> BoxedHandler` that first wraps the
   handler in a struct `Service<H, T>` holding `PhantomData<fn() -> T>` (as
   axum's `HandlerService` does), then boxes a closure that calls it. Predict
   the error, then fix it.
   *Hint:* a `Box<dyn Fn(..)>` with no lifetime written means
   `Box<dyn Fn(..) + 'static>`, and the closure now owns a value whose type
   mentions `T`.
