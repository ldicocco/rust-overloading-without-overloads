# Chapter 19 · Overloading from a Crate

You want `area(circle)`, `area(rect)` and `area(width, height)` in a real
project. You know how to build that now: Chapter 12 wrote the trait, the macro
that fills it and the macro that calls it. But you also know what crates.io is
for. Has somebody already published this? And if so, is it better than the forty
lines you would write yourself?

Somebody has, about ten times. This chapter puts those crates to work on the
problems of Part I and Chapter 12: named overload sets, optional and named
arguments, and code that depends on what a type is or can do. We will not rank
them. We will do something more useful: look at what each one *generates*, and
recognize it. You have already built nearly all of it, and that is what lets you
judge a crate in five minutes instead of adopting it on faith.

**In this chapter you will learn:**
- how the crates that offer "function overloading" divide into two families, and
  why one of them needs a nightly compiler
- how to read a macro crate by asking what trait it writes and who implements it
- why swapping the two sides of `Overload<Args> for Set` turns a closed overload
  set into an open one
- how a builder macro gives a function named, optional and default arguments, and
  how it reports a missing one
- what `spez` and `castaway` can specialize on, and why they are opposites
- how to decide between a crate, forty lines of your own, and neither

## Where the programs of this part live

The rest of the book uses the standard library only. The programs of Part VI use
crates from crates.io, so they live in a workspace of their own,
`code/ecosystem/`, with exact versions in its `Cargo.toml` and everything else
pinned by its `Cargo.lock`:

```sh
cd code/ecosystem
cargo run --example ch19_function_group
```

They are verified like all the others: outputs and diagnostics are captured, not
typed. A path that starts with `$CARGO_REGISTRY` in a diagnostic points into the
source of a crate that Cargo downloaded.

> [!NOTE]
> The versions are the latest on crates.io on 2026-12-24. Appearing in this
> chapter is not a recommendation: several of these crates describe themselves
> as experiments, and the table below shows when each was last released.

## Two families

Here are the crates that promise overloaded functions. Each was compiled and run
with a two-clause `area`, of one and two numbers.

| Crate (last release) | Compiler | A call | Clauses may differ in |
|---|---|---|---|
| overloadable 0.4.1 (2019) | nightly | `area(2.0, 5.0)` | arity, types, result |
| overloading 0.1.2 (2023) | nightly | `area(2.0, 5.0)` | arity, types |
| overloadf 0.1.8 (2023) | nightly | `area(2.0, 5.0)` | arity, types, result |
| fn_overloads 0.2.0 (2023) | nightly | `area(2.0, 5.0)` | arity, types, result |
| function_group 0.2.4 (2019) | stable | `area((2.0, 5.0))` | arity, types |
| function_overloading 1.0.0 (2025) | stable | `area((2.0, 5.0))` | arity, types, result |
| polimorphism 0.7.3 (2024) | stable | `polymorphism!(area(2.0, 5.0))` | arity, types, result |
| invoke 0.1.0 (2026) | stable | `area((2.0, 5.0))` | arity, types, result |
| overfn 0.1.2 (2023) | stable | `area!(2.0, 5.0)` | arity |

Look at the third column before you read on. What separates the first four rows
from the others, and which chapter told you why?

The first four have ordinary call syntax, and they need nightly. That is not a
coincidence. Chapter 6 showed the only way to make `area(3.0)` and
`area(2.0, 5.0)` both legal calls of one value: a type that implements the `Fn`
traits for two argument tuples, which takes the unstable features
`unboxed_closures` and `fn_traits`. These crates write exactly those impls. With
overloadable, for example, this program (checked with
`rustc 1.103.0-nightly (2026-12-22)`, not compiled by the book's harness)
printed `9 10`:

```rust
#![feature(unboxed_closures, fn_traits)]

overloadable::overloadable! {
    pub area as
    fn(side: f64) -> f64 { side * side },
    fn(w: f64, h: f64) -> f64 { w * h },
}

fn main() {
    println!("{} {}", area(3.0), area(2.0, 5.0));
}
```

A crate from 2019 still works on a compiler from the end of 2026, which says
something good about how little the feature has moved, and something less good
about how close it is to being stable.

The other five run on stable Rust, and each pays with some syntax: an extra pair
of parentheses, or a macro at the call. That is Chapter 12's trade again. The
interesting question is how each one gets there.

## `function_group`: a trait for the tuples

`code/ecosystem/examples/ch19_function_group.rs` defines the set of this
chapter's opening:

```rust
function_group! {
    fn area -> f64 {
        (c: Circle) { std::f64::consts::PI * c.r * c.r }
        (r: Rect) { r.w * r.h }
        (w: f64, h: f64) { w * h }
    }
}
```

```rust
println!("{:.3}", area((Circle { r: 1.0 },)));
println!("{:.3}", area((Rect { w: 2.0, h: 3.0 },)));
println!("{:.3}", area((2.0, 5.0)));

// `area` is a function, so it can be passed to `map` like any other.
let areas: Vec<f64> = [(1.0, 2.0), (3.0, 4.0)].into_iter().map(area).collect();
println!("{areas:?}");
```

```text
3.142
6.000
10.000
[2.0, 12.0]
```

To judge a macro crate, ask one question: *what trait does it write, and which
types implement it?* In function_group 0.2.4 the answer is in
`function_group_fn`, in `src/lib.rs`. For our group it generates, in essence,
this (an expansion, not compiled here):

```rust
trait area {
    fn area(self) -> f64;
}

fn area<T: area>(a: T) -> f64 {
    a.area()
}

impl area for (Circle,) {
    fn area(self) -> f64 {
        let (c,) = self;
        { std::f64::consts::PI * c.r * c.r }
    }
}
// ... and the same for (Rect,) and for (f64, f64)
```

Compare it with Chapter 12, where `overload!` wrote
`impl Overload<(f64, f64)> for area`. There, the *set* was the implementing type
and the arguments were a trait parameter. Here the *arguments* are the
implementing type, and each set gets a trait of its own. That choice has
consequences, and you can predict them from the expansion:

- `area` is a real function, generic over one argument. It can be passed to
  `map`, which the example does. The sets of Chapter 12 are values, not
  functions, and could not.
- The result type is written once, in the trait, so all clauses share it. A
  clause that returned a `String` would need an associated type, which this macro
  does not write.
- A function has one parameter, so the arguments must arrive as one tuple.

### Forgetting the tuple

The third point is the one that users will trip over. What does the compiler say
to someone who writes the call the natural way?
(`code/compile_fail/ch19_function_group_no_tuple.rs`; its set has the clauses
`(side: f64)` and `(w: f64, h: f64)`.)

```rust
pub fn caller() -> f64 {
    area(2.0, 5.0)
}
```

Two errors, and the order matters. The first is about the argument:

```text
error[E0277]: the trait bound `{float}: area` is not satisfied
  --> compile_fail/ch19_function_group_no_tuple.rs:14:10
   |
14 |     area(2.0, 5.0)
   |     ---- ^^^ the trait `area` is not implemented for `{float}`
   |     |
   |     required by a bound introduced by this call
   |
help: the following other types implement trait `area`
  --> compile_fail/ch19_function_group_no_tuple.rs:5:1
   |
 5 | / function_group! {
 6 | |     fn area -> f64 {
 7 | |         (side: f64) { side * side }
 8 | |         (w: f64, h: f64) { w * h }
 9 | |     }
10 | | }
   | | ^
   | | |
   | |_`(f64, f64)`
   |   `(f64,)`
note: required by a bound in `area`
  --> compile_fail/ch19_function_group_no_tuple.rs:6:8
   |
 6 |     fn area -> f64 {
   |        ^^^^ required by this bound in `area`
   = note: this error originates in the macro `function_group` (in Nightly builds, run with -Z macro-backtrace for more info)
help: use a unary tuple instead
   |
14 |     area((2.0,), 5.0)
   |          +   ++
```

Read it with the expansion in mind. The first label points at `2.0`, the first
argument, because `area` has only one parameter: it asks whether a number
implements the trait `area`. It does not; tuples do. The `help` lists them, and
they are your clauses: `(f64, f64)` and `(f64,)`. The last `help` guesses that
you meant a one-element tuple, which is wrong here. The second error is the
helpful one:

```text
error[E0061]: this function takes 1 argument but 2 arguments were supplied
  --> compile_fail/ch19_function_group_no_tuple.rs:14:5
   |
14 |     area(2.0, 5.0)
   |     ^^^^      --- unexpected argument #2 of type `{float}`
   |
note: function defined here
  --> compile_fail/ch19_function_group_no_tuple.rs:6:8
   |
 6 |     fn area -> f64 {
   |        ^^^^
help: remove the extra argument
   |
14 -     area(2.0, 5.0)
14 +     area(2.0)
   |
```

"This function takes 1 argument but 2 arguments were supplied", E0061. A reader
who knows that the set is one function of one tuple understands both errors at
once. A colleague who does not will wonder why a function defined with two
arguments takes one. That is the hidden cost of a macro that almost looks like
the language, and it is why Chapter 12 put a call macro, `ov!`, in front. (With the
tuple in place and a wrong type inside, the error is the one of Chapter 12, a
missing impl and a list of clauses: `code/compile_fail/ch19_function_group_no_clause.rs`.)

## `function_overloading`: read before you trust

function_overloading 1.0.0 builds nearly the same thing with `macro_rules!`. Its
trait has an associated type, so clauses may return different types
(`code/ecosystem/examples/ch19_function_overloading.rs`):

```rust
def! {
    describe;
    fn (n: i32) -> String {
        format!("int {n}")
    };
    fn (s: &'static str) -> usize {
        s.len()
    };
    fn (words: Vec<String>, separator: char) -> String {
        // Not the declared types: `words` is a `&Vec<String>` here, and
        // `separator` a `&char`.
        words.join(&separator.to_string())
    }
}
```

```rust
println!("{}", describe(7));
println!("{}", describe("seven"));
println!(
    "{}",
    describe((vec!["a".to_string(), "b".to_string()], '-'))
);
```

Two details deserve a second look. A clause with one argument is called without a
tuple: `describe(7)`. And the comment in the last clause says something odd about
`words`. Before you read the output, try to explain both.

```text
int 7
5
a-b
```

The first follows from Rust's syntax. The macro writes the implementing type as
`($($type),*)`, without a trailing comma. With two types that is a tuple. With
one, `(i32)` is just `i32` in parentheses. So the one-argument clause implements
the trait for `i32` itself.

The second is a decision of the macro. Its trait method takes `&self`, and the
body begins with `let (words, separator) = self;`. Destructuring a reference
gives references, so inside the clause `words` is a `&Vec<String>` although you
declared a `Vec<String>`. Reading works, thanks to auto-dereferencing. Moving
does not: a clause cannot return `words`, or store it, without cloning. Nothing
in the crate's README says so. You find it by reading thirty lines of source, or
by meeting a confusing error a month later.

This is the general lesson about small macro crates. The macro is short, you can
read it, and you should.

## `overfn` and `polimorphism`: a macro at the call

overfn takes another road entirely
(`code/ecosystem/examples/ch19_overfn.rs`):

```rust
#[overload]
fn area(side: f64) -> f64 {
    side * side
}

#[overload]
fn area(w: f64, h: f64) -> f64 {
    w * h
}

macros!(); // writes `macro_rules! area`
```

```rust
println!("{} {}", area!(3.0), area!(2.0, 5.0));
// What the attribute left behind: two ordinary functions.
println!("{} {}", area_1(3.0), area_2(2.0, 5.0));
```

```text
9 10
9 10
```

There is no trait here at all. The attribute renames each function after its
number of parameters, `area_1` and `area_2`, as the second line of `main`
proves, and `macros!()` writes a `macro_rules! area` with one arm per arity. The
macro counts the arguments you typed. It never sees a type, so it cannot choose
by type (`code/compile_fail/ch19_overfn_same_arity.rs`):

```rust
#[overload]
fn area(side: f64) -> f64 {
    side * side
}

#[overload]
fn area(name: &str) -> String {
    format!("the area of {name}")
}
```

```text
error: custom attribute panicked
  --> compile_fail/ch19_overfn_same_arity.rs:11:1
   |
11 | #[overload]
   | ^^^^^^^^^^^
   |
   = help: message: Function area with 1 arguments already exists
```

"Custom attribute panicked", and the panic's message as `help`. To know that
`area` with one argument already exists, the attribute must remember the
functions it saw before. It does, in a global table inside the procedural macro
(the `static FUNCTIONS` in its `src/lib.rs`), and `macros!()` must come after all
of them in the file. Chapter 13's macros were functions from tokens to tokens,
and gave the same output for the same input. This one is not, and depends on the
order in which the compiler expands macros. For arity alone, a hand-written
`macro_rules!` with two arms does the same with less machinery.

polimorphism 0.7.3 puts the macro at the call, like `ov!`:
`polymorphism!(area(2.0, 5.0))`. It defines the overloads as methods of a type
`Local<Args>`, one inherent impl for each tuple of argument types, so the choice
is made by the type of `Local((2.0, 5.0))`. An empty `polymorphism!();` must come
first in the crate, because that is what defines `Local`. Its README calls it a
proof of concept and asks you not to use it in production, and we take the
author's word for it.

## `invoke`: turning a closed set into an open one

The last stable crate has no macro. invoke 0.1.0 is, in essence, one trait and
one function:

```rust
pub trait Invoke<Tag> {
    type Output;
    fn invoke(self) -> Self::Output;
}

pub fn invoke<Tag, Args: Invoke<Tag>>(_: Tag, args: Args) -> <Args as Invoke<Tag>>::Output {
    args.invoke()
}
```

Put it next to the trait of Chapter 12 and look at who plays which role:

| | Implementing type | Trait parameter |
|---|---|---|
| Chapter 12 | the set: `area` | the arguments: `(f64, f64)` |
| invoke | the arguments: `(f64, f64)` | the set: `Area` |

It is the same relation, "this set accepts these arguments", written the other
way round. It looks like a matter of taste. Chapter 12 ended with a limitation:
another crate cannot add a clause to a set. Does the swap change that? Decide
before you continue; the orphan rules of Chapter 6 are all you need.

The library `ecosystem_examples` (`code/ecosystem/src/lib.rs`) defines the set:

```rust
/// The name of the overload set: a tag, not a set of impls.
pub struct Area;

/// `area(args)`: the overload is chosen by the type of `args`.
pub fn area<Args: Invoke<Area>>(args: Args) -> Args::Output {
    invoke(Area, args)
}

impl Invoke<Area> for f64 {
    type Output = f64;
    fn invoke(self) -> f64 {
        self * self
    }
}

impl Invoke<Area> for (f64, f64) {
    type Output = f64;
    fn invoke(self) -> f64 {
        self.0 * self.1
    }
}
```

The example `code/ecosystem/examples/ch19_open_set.rs` is another crate. It has a
type of its own and wants `area` to accept it:

```rust
struct Triangle {
    base: f64,
    height: f64,
}

/// Foreign trait, foreign tag, local type: the orphan rules accept it.
impl Invoke<Area> for Triangle {
    type Output = f64;
    fn invoke(self) -> f64 {
        self.base * self.height / 2.0
    }
}
```

```rust
println!("{}", area(3.0));
println!("{}", area((2.0, 5.0)));
println!(
    "{}",
    area(Triangle {
        base: 4.0,
        height: 3.0
    })
);
```

```text
9
10
6
```

It compiles. The trait `Invoke` is foreign and so is the tag `Area`, but the
implementing type `Triangle` is local, and that is enough. In Chapter 12 the
implementing type was the foreign set, and the local type sat inside a tuple,
where the orphan rules do not see it.

The tuple has not become transparent, though. A clause with two arguments, one
of them ours, is still refused (`code/compile_fail/ch19_foreign_tuple.rs`):

```rust
pub struct Triangle;

impl Invoke<Area> for (Triangle, f64) {
    type Output = f64;
    fn invoke(self) -> f64 {
        self.1
    }
}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for arbitrary types
 --> compile_fail/ch19_foreign_tuple.rs:9:1
  |
9 | impl Invoke<Area> for (Triangle, f64) {
  | ^^^^^------------^^^^^---------------
  |      |                |
  |      |                this is not defined in the current crate because tuples are always foreign
  |      this is not defined in the current crate because this is a foreign trait
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```

The labels say it plainly: `Invoke` "is a foreign trait", and the tuple is not
ours "because tuples are always foreign", whatever is inside. (There is no label
for `Area`, which is foreign too, but a local type there would have saved the
impl.) So the swapped set is open to other crates for clauses with a *single*
argument of their own type, and closed for the rest.

What we just did has a familiar shape. axum's `FromRequestParts` is open because
users implement it *for their type*. `Invoke` moves the extension point to the
same place. When you design a set that others should extend, decide who the
implementing type is first: that decision, and not the macro on top, is the one
your users will feel.

## Named and optional arguments

Many functions that people want to overload are really one function with optional
arguments. Chapter 3 collected the tools: `Option` parameters, a `Default`
struct, a hand-written builder. The builder reads best at the call and costs the
most to write. That is precisely the kind of work to hand to a crate.

bon 3.11.0 puts a builder in front of an ordinary function. This one is modeled on
the `connect` of Chapter 3 (`code/ecosystem/examples/ch19_bon_builder.rs`):

```rust
#[builder]
fn connect(
    host: &str,
    #[builder(default = 8080)] port: u16,
    timeout_ms: Option<u32>,
) -> String {
    match timeout_ms {
        Some(ms) => format!("{host}:{port} (timeout {ms} ms)"),
        None => format!("{host}:{port} (no timeout)"),
    }
}
```

```rust
println!("{}", connect().host("example.org").call());
println!("{}", connect().host("example.org").port(443).call());
// In any order, and without `Some`:
println!("{}", connect().timeout_ms(500).host("example.org").call());
// An `Option` that is already there goes through the `maybe_` setter:
let configured: Option<u32> = None;
println!(
    "{}",
    connect()
        .host("example.org")
        .maybe_timeout_ms(configured)
        .call()
);
```

```text
example.org:8080 (no timeout)
example.org:443 (no timeout)
example.org:8080 (timeout 500 ms)
example.org:8080 (no timeout)
```

The function's body is unchanged. After the attribute, `connect()` takes no
arguments and returns a builder with one method per parameter. The arguments have
names, they come in any order, an `Option` parameter may be left out, and its
setter takes the value without `Some`. A value that is already an `Option` goes
through a second setter, `maybe_timeout_ms`. Those two setters are a small
overload that bon resolves by name: `impl Into<Option<T>>` in Chapter 3 merged
them, at the price of inference failures when nothing fixed `T`.

What if a required argument is missing? The builder of Chapter 3 would have to
return a `Result`, or panic. Predict what bon does, then look
(`code/compile_fail/ch19_bon_missing.rs`):

```rust
pub fn caller() -> String {
    connect().port(443).call()
}
```

```text
error[E0277]: the member `bon::__::Unset<host>` was not set, but this method requires it to be set
  --> compile_fail/ch19_bon_missing.rs:12:25
   |
12 |     connect().port(443).call()
   |                         ^^^^ the member `bon::__::Unset<host>` was not set, but this method requires it to be set
   |
   = help: the trait `bon::__::IsSet` is not implemented for `bon::__::Unset<host>`
note: required for `SetPort` to implement `IsComplete`
  --> compile_fail/ch19_bon_missing.rs:5:1
   |
 5 | #[builder]
   | ^^^^^^^^^^
note: required by a bound in `ConnectBuilder::<'f1, S>::call`
  --> compile_fail/ch19_bon_missing.rs:5:1
   |
 5 | #[builder]
   | ^^^^^^^^^^ required by this bound in `ConnectBuilder::<'f1, S>::call`
   = note: this error originates in the attribute macro `builder` (in Nightly builds, run with -Z macro-backtrace for more info)
```

It does not compile, and the message is written for you: "the member
... `Unset<host>` was not set, but this method requires it to be set". That is
`#[diagnostic::on_unimplemented]` from Chapter 18. The rest shows the mechanism.
The builder has a type parameter `S` that records which members were set, and
`SetPort`, in the first note, is the state after calling `port`. The method
`call` exists for every state but requires `S: IsComplete`. Setting a member
changes the *type* of the builder.

You know this idea by another name. `S` appears in no argument that you write; it
is inferred along the chain of calls, and it records how the value was built. It
is a tag, like the chain `More<(A, More<(B, Done)>)>` of Chapter 15. The
technique is usually called *typestate*.

typed-builder 0.24.1 does the same for structs, as a derive macro. For a function
or a method, bon's attribute is the shorter way.

## Code that depends on the type

Chapter 4 chose an implementation by the traits a type has, with autoref
specialization. The technique is a macro full of reference counting, which is
easy to get wrong: a perfect thing to generate.

### `spez`: autoref specialization, generated

The three tiers of Chapter 4, with spez 0.1.2
(`code/ecosystem/examples/ch19_spez_describe.rs`):

```rust
macro_rules! describe {
    ($value:expr) => {
        spez! {
            for v = &$value;
            match<T: Display> &T -> String { format!("Display: {v}") }
            match<T: Debug> &T -> String { format!("Debug: {v:?}") }
            match<T> T -> String { format!("a {}", std::any::type_name::<T>()) }
        }
    };
}
```

```rust
println!("{}", describe!(7));
println!("{}", describe!(vec![1, 2]));
println!("{}", describe!(Opaque));
```

The macro reads like a `match` whose patterns are types with bounds, tried in
order. It writes one trait per arm and the right number of `&`, which is what you
did by hand. The example ends with one more call, from inside a generic
function:

```rust
fn in_a_generic_function<T: Debug>(value: T) -> String {
    describe!(value)
}
println!("{}", in_a_generic_function(7));
```

The argument is the same `7` as in the first call. What does it print?

```text
Display: 7
Debug: [1, 2]
a &ch19_spez_describe::Opaque
Debug: 7
```

The first call says `Display: 7`, the last `Debug: 7`. No macro can lift the
limit that Chapter 4 found: method lookup runs once, on the generic body, where
the compiler knows `T: Debug` and nothing more. The crate's documentation says so
on its first page, and recommends it only inside other macros. (The third line
prints a type name with `&` in front, because the last arm matches the reference
itself.)

### `castaway`: the other half

castaway 0.2.4 works exactly where spez does not, inside a generic function. The
example is `code/ecosystem/examples/ch19_castaway_generic.rs`:

```rust
fn describe<T: Debug + 'static>(value: T) -> String {
    match_type!(value, {
        u8 as byte => format!("the byte {byte:#04x}"),
        String as text => format!("the text {text}"),
        other => format!("something else: {other:?}"),
    })
}
```

`describe` is an ordinary generic function, and it treats two concrete types
specially. The usual reason to want this is speed. Here, a function that measures
anything printable avoids converting items that are strings already:

```rust
/// Join anything printable; when the items are already strings, borrow them.
fn total_len<T: ToString + 'static>(items: &[T]) -> (usize, &'static str) {
    match cast!(items, &[String]) {
        Ok(strings) => (strings.iter().map(String::len).sum(), "borrowed"),
        Err(items) => (
            items.iter().map(|item| item.to_string().len()).sum(),
            "converted",
        ),
    }
}
```

```rust
println!("{}", describe(10_u8));
println!("{}", describe(String::from("ten")));
println!("{}", describe(10_u16));
println!("{:?}", total_len(&["ab".to_string(), "cde".to_string()]));
println!("{:?}", total_len(&[10, 200]));
```

```text
the byte 0x0a
the text ten
something else: 10
(5, "borrowed")
(5, "converted")
```

It works because the decision is made at a different moment. `match_type!` does
not look for impls. It compares the `TypeId` of `T` with that of `u8`
(`type_eq` in `src/utils.rs`), and that comparison sits in the generated code of
each copy of `describe`, after monomorphization, when `T` is known. In each copy
the answer is a constant, so an optimized build has nothing left to decide.

And its limit is the mirror image. A `TypeId` can answer "is `T` a `u8`?". It
cannot answer "does `T` implement `Display`?":

| | Asks about | In a generic function | In a macro, on a concrete type |
|---|---|---|---|
| `spez`, Chapter 4 | traits and types | sees only the declared bounds | works |
| `castaway` | exact types | works | works, but you knew the type |
| nightly `specialization` | traits and types | works | works |

There is a neat detail inside. Casting owned values, references and slices needs
slightly different code, and castaway must choose between them from inside its
macro. It does so with impls for `&&&&&&&(..)`, `&&&&&&(..)` and so on, in
`src/internal.rs`: autoref specialization, seven levels of it, choosing how to
compare `TypeId`s.

## Choosing

| You need | Start with | Consider a crate when |
|---|---|---|
| one method for several argument types | a trait (Chapter 2) | never: the trait is the idiom |
| a closed set of signatures | two function names | the names really hurt: `overload!`, 40 lines you own |
| a set others extend | a trait on the argument type | you want `invoke`'s vocabulary; the trait is six lines |
| optional or named arguments | `Option`, a struct with `Default` | there are more than two or three: bon |
| a fallback in a macro | autoref by hand for two tiers | there are three tiers or more: spez |
| a fast path in generic code | the general path, measured | the measurement says so: castaway |

Notice how uneven the last column is. The builder and specialization crates
remove code that is long, delicate and always the same, and castaway wraps
`unsafe` code that you would rather not write. The overloading crates save forty
lines that you understand after this book, and in exchange every caller has to
learn a syntax that belongs to one crate. That is probably why none of them
became popular, while the builders did.

When you do evaluate one, the questions of this chapter apply to any macro crate:

1. What trait does it write, and who implements it? (Closed or open?)
2. What is the call, and what does the compiler say when it is wrong? Write the
   wrong call and look.
3. What do the arguments become inside the body?
4. Does it need nightly?
5. If it is abandoned tomorrow, can you replace it in an afternoon?

## Common confusions

- **"A nightly crate gives me real overloading."** It gives one value several
  call signatures through the `Fn` traits. Two functions with one name are still
  E0428; the macro turns them into one item.
- **"`area((3.0))` passes a tuple."** Parentheses around one expression do
  nothing. The one-element tuple is `(3.0,)`. Exercise 1 shows the error.
- **"An open set is better than a closed one."** An open set cannot be checked
  for completeness, and adding a clause can make someone's call ambiguous
  (Chapter 16). Open it when others need to extend it.
- **"castaway specializes on traits."** It compares types for equality. For
  traits you need autoref, which needs a concrete type.
- **"The builder's checks cost something at run time."** The states exist only
  as types. Missing arguments are found by the trait solver.

## Summary

- The crates that offer overloading implement one of two known mechanisms: the
  unstable `Fn` traits (ordinary calls, nightly only) or a trait over tuples
  (stable, with parentheses or a macro at the call). overfn counts arguments
  instead and never sees a type.
- To understand a macro crate, find the trait it writes and the type that
  implements it.
- `Overload<Args> for Set` is closed to other crates. `Invoke<Set> for Args` is
  open for single arguments of a local type, because the local type is the
  implementing type. A tuple is always foreign.
- bon turns a function into a builder with named, optional and default arguments.
  A type parameter records what was set, so a missing argument is a compile
  error with a readable message.
- spez generates autoref specialization: traits, but only for concrete types.
  castaway compares `TypeId`s: exact types, but inside generic functions.
- Prefer a crate when it removes long, delicate code (builders, specialization),
  and a trait of your own when it only saves a few lines.

## Exercises

1. In the set of `ch19_function_group_no_tuple`, what does the compiler say about
   `area((3.0))`? Predict the error code, the type it complains about, and
   whether its suggestion is right this time.
   *Hint:* what is the type of `(3.0)`?

2. With the library `ecosystem_examples`, define a second set, `Perimeter`, that
   accepts a width and a height. Then write a generic function that adds the
   areas of a collection of anything `area` accepts, as long as the result is an
   `f64`. *Hint:* `Perimeter` is your type, so what do the orphan rules say about
   an impl for a bare tuple? For the second part, a bound can fix an associated
   type.

3. bon also works on methods, with `#[bon]` on the impl block. Give a `Rect` a
   constructor whose height defaults to its width, and a method `scale` whose two
   factors both default to 1. *Hint:* an `Option` parameter can compute its
   default from another parameter; `#[builder(default = ..)]` is enough for a
   constant.

4. Add a fourth tier to the `describe!` of this chapter, in front of the others,
   for values that implement `std::error::Error`. Why must it come first?
   *Hint:* which other trait does every error implement?

5. A colleague proposes function_overloading for the public API of a library, so
   that `describe` accepts an `i32`, a `&str` or a pair. Write three arguments
   against it, using what you know about the generated code, and an alternative.
   *Hint:* who can see the trait, what happens to owned arguments, and what will
   the documentation of `describe` show?
