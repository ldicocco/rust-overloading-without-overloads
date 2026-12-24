# Chapter 6 · Coherence, Overlap and the Tag Parameter

Chapter 5 ended with two helpers, `signature_of_1` for functions of one argument
and `signature_of_2` for functions of two, and a question: can one function
accept both? The plan almost writes itself. Make a trait, `Handler`, with one
method, `call`. Implement it for every function of one argument, and again for
every function of two arguments. Then write `fn run<H: Handler>(h: H)` and let
the trait system pick the right impl for whatever function the caller passes.

Here is the first attempt, with functions that take `u8` arguments so that
nothing distracts from the shape:

```rust
pub trait Handler {
    fn call(self) -> String;
}

impl<F: Fn(u8) -> String> Handler for F {
    fn call(self) -> String {
        self(1)
    }
}

impl<F: Fn(u8, u8) -> String> Handler for F {
    fn call(self) -> String {
        self(1, 2)
    }
}
```

The two impls look as different as impls can be: one is for functions of one
argument, the other for functions of two. No closure you could write is both.
And yet the compiler rejects the program. This chapter explains why, and then
shows the small change that makes it work: a type parameter on the trait that
appears in no method and is never written by any caller, but whose presence
changes everything. It is the *tag*, and from here on it is in every chapter.
Along the way, the chapter covers the rules that decide which impls may exist
at all, and how to store a tag inside a struct without paying for it.

**In this chapter you will learn:**
- what coherence is, and why the compiler rejects two blanket impls whose
  bounds look mutually exclusive
- how a type parameter that differs between impls (a tag) makes them distinct,
  and how the compiler infers it so that callers never write it
- what happens when two impls could apply: the ambiguity error, and how to
  resolve it
- the orphan rules: which crate may implement which trait for which type
- when the compiler may assume that a type does *not* implement a trait, and
  why that depends on who owns the trait
- why a tag must be a parameter of the trait, not just of the impl
- how to store a tag in a struct with `PhantomData`, and why the right choice is
  `PhantomData<fn() -> T>`

## Coherence and the overlap check

A *blanket impl* is an impl for a type parameter rather than for a named type:
`impl<F: Fn(u8) -> String> Handler for F` implements `Handler` for every type
`F` that satisfies the bound. Blanket impls are what makes the plan above
possible: you cannot list every function in advance, but you can describe them
all by a bound.

Rust requires that for any trait and any type, at most one impl applies. This
property is called *coherence*. Without it, a call such as `h.call()` could have
two meanings, and worse, which meaning it had could depend on which crates were
compiled together. With it, the meaning of a trait method call never depends on
anything but the types involved.

To enforce coherence, the compiler checks every pair of impls of the same trait
for *overlap*. Roughly: it takes the *heads* of the two impls (the part
`Handler for F`, also called the impl *header*), and asks whether some choice of
types could make them describe the same trait-and-type pair. If so, it then asks
whether it can *prove* that the two impls' `where` clauses can never both hold
for that type. If it cannot prove it, the impls overlap, and the program is
rejected (`code/compile_fail/ch06_overlap_without_tag.rs`):

```text
error[E0119]: conflicting implementations of trait `Handler`
  --> compile_fail/ch06_overlap_without_tag.rs:15:1
   |
 9 | impl<F: Fn(u8) -> String> Handler for F {
   | --------------------------------------- first implementation here
...
15 | impl<F: Fn(u8, u8) -> String> Handler for F {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation
```

Error E0119, "conflicting implementations of trait `Handler`". "first
implementation here" marks the impl for `Fn(u8)`, "conflicting implementation"
the one for `Fn(u8, u8)`. Notice what the diagnostic does not say: it names no
type that implements both. The compiler did not find a counterexample. It
failed to find a proof.

The heads are the problem. Both are `Handler for F`, with `F` a type
parameter: any type at all can play `F` in both. So everything rests on the
bounds. To accept the program, the compiler would need to know that no type
implements both `Fn(u8) -> String` and `Fn(u8, u8) -> String`. Is that even
true? For closures and function items, yes: each has exactly one signature. But
the `Fn` traits are traits, and nothing in the type system forbids a type from
implementing one of them twice, for two different argument tuples. On stable
Rust you cannot write such an impl, because implementing the `Fn` traits
yourself is unstable. On nightly you can. This program was checked with
`rustc 1.103.0-nightly (2026-12-22)`; it is not compiled by the book's harness:

```rust
#![feature(unboxed_closures, fn_traits)]

struct Both;

impl FnOnce<(u8,)> for Both {
    type Output = String;
    extern "rust-call" fn call_once(self, (a,): (u8,)) -> String {
        format!("one argument: {a}")
    }
}

impl FnOnce<(u8, u8)> for Both {
    type Output = String;
    extern "rust-call" fn call_once(self, (a, b): (u8, u8)) -> String {
        format!("two arguments: {a}, {b}")
    }
}

fn main() {
    println!("{}", Both(1));
    println!("{}", Both(1, 2));
}
```

It printed `one argument: 1` and `two arguments: 1, 2`. A value of type `Both`
is callable with one argument and with two: true overloading, through the same
`FnOnce<Args>` trait you met in Chapter 5, implemented for two different `Args`.
(Chapter 18 comes back to this as a glimpse of what Rust might offer one day.)
The coherence rules must hold for every program, including this one, so the
overlap check is right to refuse: `Both` (given `Fn` impls as well) would
implement both bounds, and `Handler` would have two impls for it.

The lesson is general. **Bounds do not keep blanket impls apart; heads do.**
Two blanket impls over the same type parameter overlap unless the compiler can
prove their bounds incompatible, and it almost never can.

## The tag: a parameter that makes heads differ

If heads are what keeps impls apart, make the heads differ. Give the trait a
type parameter, and give it a different value in each impl. The obvious value is
the one Chapter 5 revealed: the tuple of the argument types
(`code/examples/ch06_tag_parameter.rs`):

```rust
/// `T` is the tag: it appears in no method, only in the impl headers.
pub trait Handler<T> {
    fn call(self) -> String;
}

impl<F: Fn(u8) -> String> Handler<(u8,)> for F {
    fn call(self) -> String {
        self(1)
    }
}

impl<F: Fn(u8, u8) -> String> Handler<(u8, u8)> for F {
    fn call(self) -> String {
        self(1, 2)
    }
}
```

The heads are now `Handler<(u8,)> for F` and `Handler<(u8, u8)> for F`. To
overlap, they would have to describe the same trait for some type, which means
`(u8,)` would have to equal `(u8, u8)`. A tuple of one element is never a tuple
of two: the heads cannot unify, whatever `F` is, and the bounds no longer
matter. Coherence is established by looking at the heads alone.

`T` appears in no method signature. Its only job is to make the heads
different. A type parameter used this way is called a *tag* in this book (axum
calls its tag `T`, Bevy calls its own `Marker`).

![Without a tag, both impls have the head `F: Handler` and overlap. With a tag, the heads differ, and for a given function only one impl's bound can hold, which fixes the tag.](../images/ch06-heads.svg)

A function that accepts handlers must now be generic over the tag too:

```rust
/// Generic over the tag too; callers never write it.
fn run<T, H: Handler<T>>(handler: H) -> String {
    handler.call()
}
```

Here are two functions to pass, of different arities:

```rust
fn one(a: u8) -> String {
    format!("one argument: {a}")
}

fn two(a: u8, b: u8) -> String {
    format!("two arguments: {a} and {b}")
}
```

```rust
println!("{}", run(one));
println!("{}", run(two));
println!("{}", run(|a: u8| format!("a closure got {a}")));
println!("{}", run(|a: u8, b: u8| format!("a closure got {}", a + b)));
```

Before you run it: in `run(one)`, nobody says what `T` is. Will the compiler
accept that, and if so, how does it decide?

```text
one argument: 1
two arguments: 1 and 2
a closure got 1
a closure got 3
```

It compiles, and each call reaches the right impl.

## How the compiler finds the tag

Follow `run(one)` the way the compiler does. `run<T, H: Handler<T>>` creates the
obligation `fn(u8) -> String {one}: Handler<?T>`, where `?T` stands for a type
not yet known. To discharge it, the compiler looks for impls of `Handler` whose
head can match:

- `impl<F: Fn(u8) -> String> Handler<(u8,)> for F` matches with
  `F = fn(u8) -> String {one}` and `?T = (u8,)`. Its bound,
  `F: Fn(u8) -> String`, holds.
- `impl<F: Fn(u8, u8) -> String> Handler<(u8, u8)> for F` matches with
  `?T = (u8, u8)`. Its bound, `F: Fn(u8, u8) -> String`, does not hold for
  `one`.

Exactly one impl can apply, so the compiler commits to it, and in doing so
learns `?T = (u8,)`. Notice that, unlike the method lookup of Chapter 4, there
is no order here. The compiler does not try the first impl and fall back to the
second; it considers every impl whose head can match, and succeeds only if
exactly one survives. Swapping the two impls in the source changes nothing, and
there is no way to give one of them priority. The compiler did not deduce `T`
from anything you wrote: it read it off the only impl that fits. The second call
goes through the same steps and lands on the other impl. This way of getting a
type parameter is worth a name, and this book calls it *inference by unique
candidate*: the tag is inferred because exactly one impl can apply. Chapter 16
looks at it more closely, and at what happens when the "exactly one" stops being
true.

The tag can carry more than a fixed tuple. In
`code/examples/ch06_inferred_tag.rs` the argument types are generic: anything
that can be parsed from a string, through a trait `FromArg` implemented for a
few types:

```rust
/// Arguments are parsed from strings; a few types know how.
pub trait FromArg: Sized {
    fn from_arg(arg: &str) -> Option<Self>;
}

impl FromArg for u8 {
    fn from_arg(arg: &str) -> Option<u8> {
        arg.parse().ok()
    }
}

impl FromArg for bool {
    fn from_arg(arg: &str) -> Option<bool> {
        arg.parse().ok()
    }
}

impl FromArg for String {
    fn from_arg(arg: &str) -> Option<String> {
        Some(arg.to_string())
    }
}
```

The impls are generic over the argument types `A` and `B`, and the tag is the
tuple of those type parameters. A helper prints the tag the compiler inferred,
in the spirit of `signature_of` from Chapter 5:

```rust
pub trait Handler<T> {
    fn call(self, args: &[&str]) -> Option<String>;
}

impl<F, A> Handler<(A,)> for F
where
    F: Fn(A) -> String,
    A: FromArg,
{
    fn call(self, args: &[&str]) -> Option<String> {
        Some(self(A::from_arg(args.first()?)?))
    }
}

impl<F, A, B> Handler<(A, B)> for F
where
    F: Fn(A, B) -> String,
    A: FromArg,
    B: FromArg,
{
    fn call(self, args: &[&str]) -> Option<String> {
        Some(self(
            A::from_arg(args.first()?)?,
            B::from_arg(args.get(1)?)?,
        ))
    }
}

/// The tag inferred for `handler`, as a string.
fn tag_of<T, H: Handler<T>>(_: &H) -> &'static str {
    type_name::<T>()
}
```

```rust
fn square(n: u8) -> String {
    let n = u32::from(n);
    (n * n).to_string()
}

fn greet(name: String, loud: bool) -> String {
    if loud {
        format!("HELLO, {}!", name.to_uppercase())
    } else {
        format!("hello, {name}")
    }
}
```

```rust
println!("square: tag {}", tag_of(&square));
println!("greet:  tag {}", tag_of(&greet));
println!("{:?}", square.call(&["12"]));
println!("{:?}", greet.call(&["ada", "true"]));
println!("{:?}", greet.call(&["ada", "maybe"]));
```

```text
square: tag (u8,)
greet:  tag (alloc::string::String, bool)
Some("144")
Some("HELLO, ADA!")
None
```

For `greet`, the obligation `{greet}: Handler<?T>` matched the second impl, its
bound `F: Fn(A, B) -> String` was satisfied with `A = String` and `B = bool`,
and the tag became `(String, bool)`. (`type_name` prints `String` with its full
path, `alloc::string::String`; its output is meant for diagnostics and may
differ between compiler versions.) So the tag is not just "the arity". It is a
complete record of *which impl* was used and *with which types*: everything the
compiler learned while proving that `greet` is a handler. This is the first
appearance of a thread that runs through the whole book: **the tag is the
proof**. Chapter 16 makes that phrase precise.

The rest of the program is ordinary: `call` uses the argument types, through
`FromArg`, to turn strings into arguments, and the last line shows a failed
parse (`"maybe"` is not a `bool`) turning into `None`. You have just built the
core of what axum does for HTTP requests, with strings in place of requests.
Chapter 7 grows it into a complete framework.

## When two impls fit

Inference by unique candidate needs a *unique* candidate. A type that
implements `Handler` with two different tags breaks it
(`code/compile_fail/ch06_ambiguous_tag.rs`). Closures cannot do that, but a
struct with two impls written by hand can:

```rust
/// Implemented by hand, twice.
pub struct Both;

impl Handler<(u8,)> for Both {
    fn call(self) -> String {
        "one".to_string()
    }
}

impl Handler<(u8, u8)> for Both {
    fn call(self) -> String {
        "two".to_string()
    }
}

pub fn caller() -> String {
    run(Both)
}
```

```text
error[E0283]: type annotations needed
  --> compile_fail/ch06_ambiguous_tag.rs:29:5
   |
29 |     run(Both)
   |     ^^^ ---- type must be known at this point
   |     |
   |     cannot infer type of the type parameter `T` declared on the function `run`
   |
note: multiple `impl`s satisfying `Both: Handler<_>` found
  --> compile_fail/ch06_ambiguous_tag.rs:16:1
   |
16 | impl Handler<(u8,)> for Both {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
22 | impl Handler<(u8, u8)> for Both {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `run`
  --> compile_fail/ch06_ambiguous_tag.rs:8:14
   |
 8 | fn run<T, H: Handler<T>>(handler: H) -> String {
   |              ^^^^^^^^^^ required by this bound in `run`
help: consider specifying the generic arguments
   |
29 |     run::<T, Both>(Both)
   |        +++++++++++
```

Error E0283, "type annotations needed". The main label is precise: the compiler
"cannot infer type of the type parameter `T` declared on the function `run`".
The first note says why, and it is exactly the situation the previous section
excluded: "multiple `impl`s satisfying `Both: Handler<_>` found", with both
impls marked. The second note points at the bound in `run` that created the
obligation. The `help` suggests the fix: write the generic arguments yourself.
With `run::<(u8,), _>(Both)` the tag is given, only one impl matches, and the
program compiles (Exercise 3).

Notice that the impls themselves are fine: their heads have different tags, so
they do not overlap, and coherence is satisfied. Coherence guarantees at most
one impl *per tag*; inference needs at most one impl *per call*. The two are
different guarantees, and the second one can be broken from far away: a new
impl added elsewhere can turn a working call into this error. Chapter 16 shows
that happening, and Chapter 18 treats it as the design hazard it is.

## Who may write which impl: the orphan rules

Coherence must hold for the whole program, which is assembled from many crates
that never see each other's code. If two crates could each write an impl of the
same trait for the same type, compiling them together would break coherence,
and neither crate could have known. Picture two libraries, each of which
implements `Display` for `(u8, u8)` in its own way, and an application that
depends on both: which `Display` would `format!("{}", (1u8, 2u8))` use? Neither
library did anything wrong in isolation; the conflict exists only in the
combination. The *orphan rules* prevent that by deciding,
for every impl, which crate is allowed to write it.

In their simplest form: you may implement a trait for a type if the trait is
defined in your crate, or the type is. An impl of a trait you do not own for a
type you do not own is an *orphan*, and it is rejected
(`code/compile_fail/ch06_orphan.rs`):

```rust
impl Display for (u8, u8) {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.0, self.1)
    }
}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for arbitrary types
 --> compile_fail/ch06_orphan.rs:6:1
  |
6 | impl Display for (u8, u8) {
  | ^^^^^^^^^^^^^^^^^--------
  |                  |
  |                  this is not defined in the current crate because tuples are always foreign
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```

Error E0117. The label under the type explains the part that surprises people:
"this is not defined in the current crate because tuples are always foreign".
A tuple of your own types would be foreign too; no crate owns tuples. The notes
give the rule in the compiler's words and the standard remedies: define your own
trait, or wrap the type in a new type of your own.

A blanket impl of a foreign trait is an orphan for the same reason, since its
type parameter covers types of every crate (`code/compile_fail/ch06_orphan_generic.rs`):

```rust
impl<T: Named> Display for T {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", T::NAME)
    }
}
```

```text
error[E0210]: type parameter `T` must be used as an argument to some local type (e.g., `MyStruct<T>`)
  --> compile_fail/ch06_orphan_generic.rs:11:6
   |
11 | impl<T: Named> Display for T {
   |      ^ uncovered type parameter
   |
   = note: implementing a foreign trait is only possible if at least one of the types for which it is implemented is local
   = note: only traits defined in the current crate can be implemented for a type parameter
```

Error E0210. The label calls `T` an "uncovered type parameter": a type parameter
that is not wrapped in any local type. `impl<T> Display for Wrapper<T>` would be
fine, because `Wrapper<T>` is local even though `T` is not.

The real rules are more detailed than "your trait or your type": for a trait
with type parameters, a local type in the right position of the trait's
parameters also suffices, which is why `impl From<MyType> for Vec<u8>` is
allowed. The Rust Reference's section on implementations states them exactly.
For this book, the simple form and one more idea are enough.

### Fundamental types and traits

A handful of items in the standard library are marked `#[fundamental]`, an
unstable attribute that only the standard library may use. For a type such as
`&T`, `&mut T`, `Box<T>` or `Pin<T>`, it means "this wrapper does not hide its
contents from the orphan rules": `Box<MyType>` counts as local, so you may write
`impl Display for Box<MyType>`. For a trait, it means something subtler: the
standard library promises never to add an impl of that trait for an existing
type without it being a breaking change, so other crates may rely on a type
*not* implementing it. The traits with this promise include `Sized` and the
three `Fn` traits. In the standard library's source (rust-src for Rust 1.101.0,
`library/core/src/ops/function.rs`), each `Fn` trait carries the attribute and a
comment with the reason:

```rust
#[fundamental] // so that regex can rely that `&str: !FnMut`
```

The regex crate, like the standard library's `str::find`, wants one impl for
string patterns and another for closures. That is only coherent if the compiler
may assume that `&str` is not a closure. Because `FnMut` is fundamental, it may.
Chapter 2 used exactly this when it implemented its `Needle` trait both for
`char` and for every `F: FnMut(char) -> bool`.

## When the compiler may assume an impl does not exist

The last section touched the heart of the overlap check: sometimes the compiler
*may* assume that a type does not implement a trait, and sometimes it may not.
This is called *negative reasoning*, and the difference between the two cases
decides whether a design built on blanket impls compiles.

Here is a design that looks perfectly reasonable: describe any value that has
`Display`, and describe pairs element by element
(`code/compile_fail/ch06_upstream_may_add.rs`):

```rust
pub trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("{self}")
    }
}

impl<A: Describe, B: Describe> Describe for (A, B) {
    fn describe(&self) -> String {
        format!("({}, {})", self.0.describe(), self.1.describe())
    }
}
```

The heads `Describe for T` and `Describe for (A, B)` unify with `T = (A, B)`,
so the impls overlap unless the compiler can rule out `(A, B): Display`. Today
no tuple implements `Display`. Is that enough? Predict, then read:

```text
error[E0119]: conflicting implementations of trait `Describe` for type `(_, _)`
  --> compile_fail/ch06_upstream_may_add.rs:18:1
   |
12 | impl<T: Display> Describe for T {
   | ------------------------------- first implementation here
...
18 | impl<A: Describe, B: Describe> Describe for (A, B) {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation for `(_, _)`
   |
   = note: upstream crates may add a new impl of trait `std::fmt::Display` for type `(_, _)` in future versions
```

It is not enough, and the note says why: "upstream crates may add a new impl of
trait `std::fmt::Display` for type `(_, _)` in future versions". `Display` and
tuples both belong to the standard library. If a future version of `std` added
`impl<A: Display, B: Display> Display for (A, B)`, which it is allowed to do in a
minor release, this crate would suddenly contain overlapping impls and stop
compiling. Coherence must survive upgrades of your dependencies, so the compiler
refuses to rely on the absence of an impl that someone else could add.

Now replace the foreign trait by one of your own
(`code/examples/ch06_local_negative_reasoning.rs`):

```rust
/// A local trait: only this crate, or the crate that owns a type, can
/// implement it, and no crate owns tuples.
pub trait Component {}

pub trait Bundle {
    fn names(out: &mut Vec<&'static str>);
}

/// One component is a bundle.
impl<C: Component> Bundle for C {
    fn names(out: &mut Vec<&'static str>) {
        out.push(type_name::<C>());
    }
}

/// A pair of bundles is a bundle.
impl<A: Bundle, B: Bundle> Bundle for (A, B) {
    fn names(out: &mut Vec<&'static str>) {
        A::names(out);
        B::names(out);
    }
}
```

The shape is identical: a blanket impl for everything with a property, and an
impl for pairs. Will it compile?

```rust
println!("{:?}", names_of::<Position>());
println!("{:?}", names_of::<(Position, (Velocity, Health))>());
```

```text
["ch06_local_negative_reasoning::Position"]
["ch06_local_negative_reasoning::Position", "ch06_local_negative_reasoning::Velocity", "ch06_local_negative_reasoning::Health"]
```

It compiles. The difference is who could add `impl Component for (A, B)`.
`Component` belongs to this crate, so only two kinds of crate could write such
an impl: this one, which did not, and a crate that owns the type, but no crate
owns tuples (that is the E0117 rule from above). No crate, anywhere, ever, can
make a tuple implement `Component`. The compiler may therefore assume that no
tuple does, and the two impls cannot overlap.

The rule to take away: **negative reasoning is allowed when the trait is yours
(or fundamental), and refused when someone else could add the impl.** Frameworks
use the allowed case all the time. The miniature Bevy in `code/crates/mini-bevy`
does exactly this for its `Bundle` trait, which `World::spawn` accepts; Bevy
0.20 has the same pair of impls (`unsafe impl<C: Component> Bundle for C` in
`src/bundle/impls.rs`, and tuples generated by a macro):

```rust
/// What `spawn` accepts: a component, or a tuple of bundles.
pub trait Bundle: 'static {
    fn insert(self, world: &mut World, entity: Entity);
}

/// One component is a bundle.
impl<C: Component> Bundle for C {
    fn insert(self, world: &mut World, entity: Entity) {
        world.insert(entity, self);
    }
}

/// A tuple of bundles is a bundle. This impl does not overlap the one above:
/// no tuple implements `Component`, and since `Component` belongs to this
/// crate and tuples belong to none, no other crate can make one implement it.
macro_rules! impl_bundle_tuple {
    ($($B:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<$($B: Bundle),*> Bundle for ($($B,)*) {
            fn insert(self, world: &mut World, entity: Entity) {
                let ($($B,)*) = self;
                $( $B.insert(world, entity); )*
            }
        }
    };
}
overload_macros::all_tuples!(impl_bundle_tuple, 0, 12, B);
```

The miniature axum in `code/crates/mini-axum` uses the same reasoning for path
parameters: `impl<T: PathSegment> FromPath for T` beside impls of `FromPath` for
tuples of path segments, accepted because `PathSegment` is its own trait.

## The tag must be a parameter of the trait

Before tags, one more attempt at the original plan deserves a look, because it is
the first thing many people try. Why not keep `Handler` without a parameter and
put the argument type on the impl, where it is needed
(`code/compile_fail/ch06_unconstrained.rs`)?

```rust
impl<F, A> Handler for F
where
    F: Fn(A) -> String,
    A: Default,
{
    fn call(self) -> String {
        self(A::default())
    }
}
```

```text
error[E0207]: the type parameter `A` is not constrained by the impl trait, self type, or predicates
 --> compile_fail/ch06_unconstrained.rs:9:9
  |
9 | impl<F, A> Handler for F
  |         ^ unconstrained type parameter
```

Error E0207: "the type parameter `A` is not constrained by the impl trait, self
type, or predicates". The rule behind it: every type parameter of an impl must
be determined by the impl's head (or by an associated type in its bounds). Here
the head is `Handler for F`, which mentions only `F`. Given a concrete `F`, the
compiler would have no way to determine which `A` the impl is about, so the impl
would not describe one implementation but a family of them, all with the same
head. It would be the overlap problem again, inside a single impl. The only
place where `A` can be pinned down is the head, which means a parameter of the
trait. The tag is not an optional trick: it is the one place where an impl can
record the types it was chosen for.

## What should the tag record?

Any type that differs between impls will do as a tag, as far as coherence is
concerned. So why tuples of argument types? It is instructive to try the
smallest possible tag: just the number of arguments, as a const generic
(`code/examples/ch06_tag_choices.rs`):

```rust
/// The tag is a number: enough to keep apart impls of different arities.
pub trait ByArity<const N: usize> {
    fn call(self) -> String;
}

impl<F: Fn(u8) -> String> ByArity<1> for F {
    fn call(self) -> String {
        self(1)
    }
}

impl<F: Fn(u8, u8) -> String> ByArity<2> for F {
    fn call(self) -> String {
        self(1, 2)
    }
}

fn arity_of<const N: usize, H: ByArity<N>>(_: &H) -> usize {
    N
}
```

The heads `ByArity<1> for F` and `ByArity<2> for F` differ, so the impls do not
overlap, and `arity_of` reads the inferred number back. This works as long as
the argument types are fixed. As soon as they are generic, as in the `FromArg`
example earlier in the chapter, it breaks
(`code/compile_fail/ch06_arity_tag_unconstrained.rs`):

```rust
impl<F, A> ByArity<1> for F
where
    F: Fn(A) -> String,
    A: FromArg,
{
    fn call(self, args: &[&str]) -> Option<String> {
        Some(self(A::from_arg(args.first()?)?))
    }
}
```

```text
error[E0207]: the type parameter `A` is not constrained by the impl trait, self type, or predicates
  --> compile_fail/ch06_arity_tag_unconstrained.rs:13:9
   |
13 | impl<F, A> ByArity<1> for F
   |         ^ unconstrained type parameter
```

E0207 again, for the reason of the previous section: the number `1` says how
many arguments there are but not what they are, so the head does not determine
`A`. A tag has two jobs, not one. It must make the heads of different impls
differ, and it must *mention every type parameter of the impl*, so that the
impl's head determines them. A tuple of the argument types does both: different
arities give tuples of different lengths, and every argument type appears in it.

The tuple is not the only type with both properties. Bevy uses a function
pointer type built from the parameter and return types, `fn(A, B) -> R`, which
also has a different shape for each arity and mentions every type:

```rust
/// The tag is a function-pointer type: it can mention every type parameter
/// of the impl, as a tuple can.
pub trait ByPointer<Marker> {
    fn describe(&self) -> String;
}

impl<F, A, R> ByPointer<fn(A) -> R> for F
where
    F: Fn(A) -> R,
{
    fn describe(&self) -> String {
        format!("one argument, tag {}", type_name::<fn(A) -> R>())
    }
}

impl<F, A, B, R> ByPointer<fn(A, B) -> R> for F
where
    F: Fn(A, B) -> R,
{
    fn describe(&self) -> String {
        format!("two arguments, tag {}", type_name::<fn(A, B) -> R>())
    }
}

fn describe<M, H: ByPointer<M>>(handler: &H) -> String {
    handler.describe()
}
```

```rust
println!(
    "arity of one: {}, of two: {}",
    arity_of(&one),
    arity_of(&two)
);
println!("{} / {}", one.call(), two.call());
println!("{}", describe(&str::len));
println!("{}", describe(&area));
```

```text
arity of one: 1, of two: 2
one: 1 / two: 1 2
one argument, tag fn(&str) -> usize
two arguments, tag fn(f64, f64) -> f64
```

The function-pointer tag reads almost like the signature it was inferred from,
`fn(&str) -> usize` for `str::len`, and it records the return type as well.
Nothing about it is ever a real function pointer: like every tag, it is a type
that is never given a value. Libraries choose their tags for convenience, and
Chapter 7 compares the choices of axum, Actix Web and Bevy; what they all share
is the two properties above.

## Storing a tag in a struct

Frameworks rarely call a handler where they receive it. They wrap it in a
struct, store it, and call it later, and the struct often needs to remember the
tag, because the impl that knows how to call the handler is `Handler<T>`, and a
wrapper that implements something in terms of `H: Handler<T>` must name `T`.

A struct cannot simply mention a type parameter it does not use
(`code/compile_fail/ch06_unused_param.rs`):

```rust
pub struct Registered<H, T> {
    handler: H,
}
```

```text
error[E0392]: type parameter `T` is never used
 --> compile_fail/ch06_unused_param.rs:4:26
  |
4 | pub struct Registered<H, T> {
  |                          ^ unused type parameter
  |
  = help: consider removing `T`, referring to it in a field, or using a marker such as `PhantomData`
  = help: if you intended `T` to be a const parameter, use `const T: /* Type */` instead
```

Error E0392, and the first `help` names the standard solution: a marker such as
`PhantomData`. `std::marker::PhantomData<X>` is a zero-sized type that tells the
compiler "treat this struct as if it contained an `X`". Which `X` to use is a
real decision, because the struct inherits properties from it.
`code/examples/ch06_phantom_markers.rs` compares two choices:

```rust
/// Looks like it owns a `T`: `Send` only if `T` is.
pub struct OwnsTag<H, T> {
    pub handler: H,
    _tag: PhantomData<T>,
}

/// Mentions `T` as the output of a function pointer: always `Send` and `Sync`.
pub struct RecordsTag<H, T> {
    pub handler: H,
    _tag: PhantomData<fn() -> T>,
}

impl<H, T> RecordsTag<H, T> {
    pub fn new(handler: H) -> Self {
        RecordsTag {
            handler,
            _tag: PhantomData,
        }
    }
}
```

`OwnsTag` says "as if it contained a `T`". `RecordsTag` says "as if it contained
a function pointer returning `T`". Tags are often types that are not meant to
have values at all; such *marker types* are typically empty enums, which cannot
be constructed, or unit structs:

```rust
/// Marker types: they exist only to be used as tags. An enum with no variants
/// cannot even be constructed.
pub enum ViaParts {}
pub struct IsFunction;
```

The program checks some properties at compile time, with the assertion functions
of Chapter 5, and prints some sizes:

```rust
// `Rc` is neither `Send` nor `Sync`, and `ViaParts` has no values at all.
assert_send::<RecordsTag<u8, Rc<String>>>();
assert_sync::<RecordsTag<u8, Rc<String>>>();
assert_send::<RecordsTag<u8, ViaParts>>();
assert_send::<OwnsTag<u8, IsFunction>>();

println!("size of u8:                       {}", size_of::<u8>());
println!(
    "size of RecordsTag<u8, ViaParts>: {}",
    size_of::<RecordsTag<u8, ViaParts>>()
);
println!(
    "size of OwnsTag<u8, [u64; 100]>:  {}",
    size_of::<OwnsTag<u8, [u64; 100]>>()
);
```

```text
size of u8:                       1
size of RecordsTag<u8, ViaParts>: 1
size of OwnsTag<u8, [u64; 100]>:  1
handler after shortening the tag's lifetime: 7
```

All assertions compile, and the tags cost nothing: the structs are as large as
their handler, one byte, even when the tag is `[u64; 100]`. Now the difference
between the two choices. `Rc<String>` is neither `Send` nor `Sync`, yet
`RecordsTag<u8, Rc<String>>` is both, because a function pointer is always
`Send` and `Sync`, whatever it returns. `OwnsTag` with the same tag is not
`Send` (`code/compile_fail/ch06_phantom_not_send.rs`):

```rust
pub fn caller() {
    assert_send::<OwnsTag<u8, Rc<String>>>();
}
```

```text
error[E0277]: `Rc<String>` cannot be sent between threads safely
   --> compile_fail/ch06_phantom_not_send.rs:16:19
    |
 16 |     assert_send::<OwnsTag<u8, Rc<String>>>();
    |                   ^^^^^^^^^^^^^^^^^^^^^^^ `Rc<String>` cannot be sent between threads safely
    |
    = help: within `OwnsTag<u8, Rc<String>>`, the trait `Send` is not implemented for `Rc<String>`
note: required because it appears within the type `PhantomData<Rc<String>>`
   --> /rustc/4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25/library/core/src/marker.rs:811:12
    |
811 | pub struct PhantomData<T: PointeeSized>;
    |            ^^^^^^^^^^^
note: required because it appears within the type `OwnsTag<u8, Rc<String>>`
   --> compile_fail/ch06_phantom_not_send.rs:9:5
    |
  7 | pub struct OwnsTag<H, T> {
  8 |     pub handler: H,
  9 |     _tag: PhantomData<T>,
    |     ^^^^^^^^^^^^^^^^^^^^ required by this field
```

The two notes show the path, from the inside out. The first, "required because
it appears within the type `PhantomData<Rc<String>>`", says that a
`PhantomData<Rc<String>>` is as non-`Send` as an `Rc<String>`. The second,
"required because it appears within the type `OwnsTag<u8, Rc<String>>`", points
at the field that holds it, `_tag: PhantomData<T>`, with the label "required by
this field". The rest of the diagnostic, omitted here, points at the bound in
`assert_send`. (The first note's path into the standard library is in the
portable `/rustc/<commit>/...` form; see the Preface.) A tag has no values and
no one sends it anywhere; it would be absurd for it to stop a handler from
moving to another thread. That is the first reason frameworks use
`PhantomData<fn() -> T>`.

The second reason is *variance*: how the struct's subtyping follows the tag's.
For a tag that contains a lifetime, `fn() -> T` behaves like `T` itself: a
`RecordsTag` with a `&'static str` tag can be used where one with a shorter
lifetime is expected. The program checks it with a function that only compiles
if that conversion is allowed:

```rust
/// `RecordsTag` is covariant in `T`, like `fn() -> T`: a tag with a longer
/// lifetime can be used where a shorter one is expected.
fn shorten<'a>(r: RecordsTag<u8, &'static str>) -> RecordsTag<u8, &'a str> {
    r
}
```

With `PhantomData<fn(T)>`, the tag in argument position, the conversion goes the
other way and this function is rejected (Exercise 4). Finally, `PhantomData<T>`
also tells the drop checker that the struct may drop a `T`, which can make
borrows stricter; `fn() -> T` owns nothing and drops nothing.

So the rule frameworks follow: **store a tag as `PhantomData<fn() -> T>`**. axum
0.8.9 does it in `HandlerService` (`src/handler/service.rs`:
`_marker: PhantomData<fn() -> T>`), and Bevy 0.20 in `FunctionSystem`, where the
field is `marker: PhantomData<fn(In) -> (Marker, Out)>` with the comment
"PhantomData<fn()-> T> gives this safe Send/Sync impls". The miniature axum
follows axum:

```rust
/// A handler with its state bound. The tag `T` must still be a parameter of the
/// struct (an impl may only use parameters that appear in its type or trait),
/// so it is stored as `PhantomData<fn() -> T>`: the struct owns no `T`, and
/// `fn() -> T` is `Send`, `Sync` and covariant whatever `T` is.
pub struct HandlerService<H, T, S> {
    handler: H,
    state: S,
    _marker: PhantomData<fn() -> T>,
}

impl<H, T, S> HandlerService<H, T, S> {
    pub fn new(handler: H, state: S) -> Self {
        HandlerService {
            handler,
            state,
            _marker: PhantomData,
        }
    }
}

impl<H, T, S> HandlerService<H, T, S>
where
    H: Handler<T, S>,
    S: Clone,
{
    /// Handle one request with a clone of the handler and of the state.
    pub fn call(&self, req: Request) -> H::Future {
        self.handler.clone().call(req, self.state.clone())
    }
}
```

## Common confusions

- **"The overlap check looks for a type that implements both bounds."** It looks
  for a proof that none can. Two blanket impls over the same type parameter
  overlap unless the bounds are provably incompatible, which, for bounds on
  foreign traits, they almost never are.
- **"The tag carries information at run time."** It is a type, never a value.
  Handlers are not wrapped in tags, nothing of the tag exists in the compiled
  program, and a struct that records it with `PhantomData` is no bigger.
- **"Coherence guarantees that inference will work."** Coherence guarantees at
  most one impl per head. Inference needs exactly one impl that *applies to the
  call*. A type with impls for two tags is coherent and still ambiguous (E0283).
- **"Today no tuple implements `Display`, so my impl is safe."** Negative
  reasoning about a foreign trait for a foreign type is refused, because the
  owner may add the impl tomorrow. Make the trait your own, or wrap the type.
- **"Any type that differs between impls makes a good tag."** It must also
  mention every type parameter the impl uses, or the impl is rejected (E0207).
  A tuple of the argument types, or a function-pointer type built from them,
  does both jobs; an arity number does only the first.
- **"`PhantomData<T>` is the neutral choice."** It makes the struct behave as if
  it owned a `T`: it inherits `T`'s `Send` and `Sync`, its variance and its drop
  behavior. For a tag, `PhantomData<fn() -> T>` is the neutral choice.

## Summary

- Coherence: at most one impl per trait and type. The overlap check compares
  impl heads, and accepts overlapping heads only if it can prove the bounds
  incompatible.
- Two blanket impls `Handler for F` with bounds `Fn(u8)` and `Fn(u8, u8)`
  overlap (E0119): nothing forbids a type from implementing both, and on nightly
  one can.
- A tag, a trait type parameter with a different value in each impl, makes the
  heads differ: `Handler<(u8,)>` and `Handler<(u8, u8)>` never overlap.
- The compiler infers the tag because exactly one impl applies to the call
  (inference by unique candidate). The tag records which impl was used and with
  which types: the tag is the proof.
- A tag must differ between impls *and* mention every type parameter of its
  impl: a tuple of argument types or a type like `fn(A, B) -> R` does; a plain
  arity number does not.
- Two applicable impls give E0283; a turbofish resolves it.
- Orphan rules: implement a trait only if the trait or the type is local
  (E0117, E0210); tuples are always foreign; `#[fundamental]` types and traits
  adjust the rules.
- Negative reasoning is allowed for your own (or fundamental) traits and
  refused when an upstream crate could add the impl.
- A parameter that only a bound mentions is unconstrained (E0207); the tag must
  be in the trait.
- Store tags as `PhantomData<fn() -> T>`: zero-sized, always `Send` and `Sync`,
  covariant, owning nothing.

## Exercises

1. Add an impl for functions with no arguments to
   `code/examples/ch06_tag_parameter.rs`, and call `run` with a function
   `fn zero() -> String`. What tag do you choose, and why does it not overlap
   with the other two?
   *Hint:* what is the argument tuple of a function of no arguments?
2. Write two impls of `Handler<T>`: one for `F: Fn(u8) -> String` with the tag
   `(u8,)`, and one for `F: Fn(u16) -> String` with the same tag `(u8,)` (a copy
   and paste mistake). Predict what the compiler says.
   *Hint:* the tag must record what distinguishes the impls, not merely be
   present.
3. Make `run(Both)` from `code/compile_fail/ch06_ambiguous_tag.rs` compile and
   call each of the two impls once.
   *Hint:* the diagnostic's `help` shows the syntax; fill in the tag yourself.
4. In `code/examples/ch06_phantom_markers.rs`, change `RecordsTag`'s field to
   `PhantomData<fn(T)>` and compile. Which function stops compiling, and what
   does the diagnostic say?
   *Hint:* a function pointer is covariant in its return type and contravariant
   in its argument types.
5. mini-bevy implements `Bundle` for every `C: Component` and for tuples of
   bundles. Explain why this is accepted, while
   `code/compile_fail/ch06_upstream_may_add.rs` is rejected. What would happen
   if `Component` were defined in another crate, say a `mini-bevy-core`, and
   `Bundle` stayed in mini-bevy?
   *Hint:* ask, for each impl that would create an overlap, which crates are
   allowed to write it.
