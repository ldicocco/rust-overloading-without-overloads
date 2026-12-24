# Coherence, Overlap and the Tag Parameter

Chapter 5 ended with two helpers, `signature_of_1` for functions of one argument
and `signature_of_2` for functions of two, and a question: can one function
accept both? The plan almost writes itself. Make a trait, `Handler`, with one
method, `call`. Implement it for every function of one argument, and again for
every function of two arguments. Then write `fn run<H: Handler>(h: H)` and let
the trait system pick the right impl for whatever function the caller passes.

Here is the first attempt, with functions that take `u8` arguments so that
nothing distracts from the shape:

```rust
{{#include ../../code/compile_fail/ch06_overlap_without_tag.rs:impls}}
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
{{#include ../../code/compile_fail/ch06_overlap_without_tag.stderr}}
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

```rust,ignore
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
{{#include ../../code/examples/ch06_tag_parameter.rs:trait}}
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
{{#include ../../code/examples/ch06_tag_parameter.rs:run}}
```

Here are two functions to pass, of different arities:

```rust
{{#include ../../code/examples/ch06_tag_parameter.rs:handlers}}
```

```rust
{{#include ../../code/examples/ch06_tag_parameter.rs:calls}}
```

Before you run it: in `run(one)`, nobody says what `T` is. Will the compiler
accept that, and if so, how does it decide?

```text
{{#include ../../code/output/ch06_tag_parameter.txt}}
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
{{#include ../../code/examples/ch06_inferred_tag.rs:from_arg}}
```

The impls are generic over the argument types `A` and `B`, and the tag is the
tuple of those type parameters. A helper prints the tag the compiler inferred,
in the spirit of `signature_of` from Chapter 5:

```rust
{{#include ../../code/examples/ch06_inferred_tag.rs:handler}}
```

```rust
{{#include ../../code/examples/ch06_inferred_tag.rs:handlers}}
```

```rust
{{#include ../../code/examples/ch06_inferred_tag.rs:calls}}
```

```text
{{#include ../../code/output/ch06_inferred_tag.txt}}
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
{{#include ../../code/compile_fail/ch06_ambiguous_tag.rs:both}}
```

```text
{{#include ../../code/compile_fail/ch06_ambiguous_tag.stderr}}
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
{{#include ../../code/compile_fail/ch06_orphan.rs:impl}}
```

```text
{{#include ../../code/compile_fail/ch06_orphan.stderr}}
```

Error E0117. The label under the type explains the part that surprises people:
"this is not defined in the current crate because tuples are always foreign".
A tuple of your own types would be foreign too; no crate owns tuples. The notes
give the rule in the compiler's words and the standard remedies: define your own
trait, or wrap the type in a new type of your own.

A blanket impl of a foreign trait is an orphan for the same reason, since its
type parameter covers types of every crate (`code/compile_fail/ch06_orphan_generic.rs`):

```rust
{{#include ../../code/compile_fail/ch06_orphan_generic.rs:impl}}
```

```text
{{#include ../../code/compile_fail/ch06_orphan_generic.stderr}}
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
three `Fn` traits. In the standard library's source (rust-src for Rust 1.100.1,
`library/core/src/ops/function.rs`), each `Fn` trait carries the attribute and a
comment with the reason:

```rust,ignore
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
{{#include ../../code/compile_fail/ch06_upstream_may_add.rs:impls}}
```

The heads `Describe for T` and `Describe for (A, B)` unify with `T = (A, B)`,
so the impls overlap unless the compiler can rule out `(A, B): Display`. Today
no tuple implements `Display`. Is that enough? Predict, then read:

```text
{{#include ../../code/compile_fail/ch06_upstream_may_add.stderr}}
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
{{#include ../../code/examples/ch06_local_negative_reasoning.rs:impls}}
```

The shape is identical: a blanket impl for everything with a property, and an
impl for pairs. Will it compile?

```rust
{{#include ../../code/examples/ch06_local_negative_reasoning.rs:calls}}
```

```text
{{#include ../../code/output/ch06_local_negative_reasoning.txt}}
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
{{#include ../../code/crates/mini-bevy/src/world.rs:bundle}}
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
{{#include ../../code/compile_fail/ch06_unconstrained.rs:impl}}
```

```text
{{#include ../../code/compile_fail/ch06_unconstrained.stderr}}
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
{{#include ../../code/examples/ch06_tag_choices.rs:by_arity}}
```

The heads `ByArity<1> for F` and `ByArity<2> for F` differ, so the impls do not
overlap, and `arity_of` reads the inferred number back. This works as long as
the argument types are fixed. As soon as they are generic, as in the `FromArg`
example earlier in the chapter, it breaks
(`code/compile_fail/ch06_arity_tag_unconstrained.rs`):

```rust
{{#include ../../code/compile_fail/ch06_arity_tag_unconstrained.rs:impl}}
```

```text
{{#include ../../code/compile_fail/ch06_arity_tag_unconstrained.stderr}}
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
{{#include ../../code/examples/ch06_tag_choices.rs:by_pointer}}
```

```rust
{{#include ../../code/examples/ch06_tag_choices.rs:calls}}
```

```text
{{#include ../../code/output/ch06_tag_choices.txt}}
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
{{#include ../../code/compile_fail/ch06_unused_param.rs:struct}}
```

```text
{{#include ../../code/compile_fail/ch06_unused_param.stderr}}
```

Error E0392, and the first `help` names the standard solution: a marker such as
`PhantomData`. `std::marker::PhantomData<X>` is a zero-sized type that tells the
compiler "treat this struct as if it contained an `X`". Which `X` to use is a
real decision, because the struct inherits properties from it.
`code/examples/ch06_phantom_markers.rs` compares two choices:

```rust
{{#include ../../code/examples/ch06_phantom_markers.rs:structs}}
```

`OwnsTag` says "as if it contained a `T`". `RecordsTag` says "as if it contained
a function pointer returning `T`". Tags are often types that are not meant to
have values at all; such *marker types* are typically empty enums, which cannot
be constructed, or unit structs:

```rust
{{#include ../../code/examples/ch06_phantom_markers.rs:markers}}
```

The program checks some properties at compile time, with the assertion functions
of Chapter 5, and prints some sizes:

```rust
{{#include ../../code/examples/ch06_phantom_markers.rs:checks}}
```

```text
{{#include ../../code/output/ch06_phantom_markers.txt}}
```

All assertions compile, and the tags cost nothing: the structs are as large as
their handler, one byte, even when the tag is `[u64; 100]`. Now the difference
between the two choices. `Rc<String>` is neither `Send` nor `Sync`, yet
`RecordsTag<u8, Rc<String>>` is both, because a function pointer is always
`Send` and `Sync`, whatever it returns. `OwnsTag` with the same tag is not
`Send` (`code/compile_fail/ch06_phantom_not_send.rs`):

```rust
{{#include ../../code/compile_fail/ch06_phantom_not_send.rs:caller}}
```

```text
{{#include ../../code/compile_fail/ch06_phantom_not_send.stderr:1:19}}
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
{{#include ../../code/examples/ch06_phantom_markers.rs:covariant}}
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
{{#include ../../code/crates/mini-axum/src/handler.rs:handler_service}}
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
