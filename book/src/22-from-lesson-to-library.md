# From Lesson to Library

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
{{#include ../../code/tupled/examples/bot.rs:context}}
```

Two extractors: who is speaking, and the next word of the message, parsed.

```rust
{{#include ../../code/tupled/examples/bot.rs:extractors}}
```

The commands are functions whose signatures say what they need:

```rust
{{#include ../../code/tupled/examples/bot.rs:commands}}
```

And they go into a standard map:

```rust
{{#include ../../code/tupled/examples/bot.rs:main}}
```

Before you look at the output: `add 2` lacks an argument, and so does `roll`. Do
they get the same answer?

```text
{{#include ../../code/output/tupled_bot.txt}}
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
{{#include ../../code/compile_fail/ch22_two_frameworks.rs:two}}
```

The context is the same type in both, `Ctx`. `Name` implements `FromCtx`. Does
the handler compile?

```text
{{#include ../../code/compile_fail/ch22_two_frameworks.stderr}}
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
{{#include ../../code/tupled/src/handler.rs:context}}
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
{{#include ../../code/compile_fail/ch22_lab_wrong_argument.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch22_lab_wrong_argument.stderr}}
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
{{#include ../../code/examples/ch22_two_halves.rs:function}}
```

This is overlap-free for the reason you know from Chapter 6: the tuples `(A,)`
and `(A, B)` are different types. Notice what is missing: no argument has a
bound. *Every* function of two arguments implements `Function<(A, B)>`.

The second half knows contexts and nothing about functions. A tuple of
extractors is an extractor:

```rust
{{#include ../../code/examples/ch22_two_halves.rs:from_words}}
```

And the two meet in one generic function, without a macro and without an arity:

```rust
{{#include ../../code/examples/ch22_two_halves.rs:run}}
```

Before you run it: the third call takes a tuple as its first argument, and we
did nothing to allow that. Does it compile?

```text
{{#include ../../code/output/ch22_two_halves.txt}}
```

It does. `(&str, u32)` implements `FromWords` like every other pair, so tuples
can be nested. In Bevy this is a documented feature, the way to pass more
parameters than the arity cap allows (Chapter 10). Here it came for free with
the split.

### What the compiler says now

Here is the same mistake as before, with `tupled`
(`code/compile_fail/ch22_wrong_argument.rs`):

```rust
{{#include ../../code/compile_fail/ch22_wrong_argument.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch22_wrong_argument.stderr}}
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
{{#include ../../code/tupled/src/function.rs:function}}
```

Ignore `__seal` for a moment. The impls come from a declarative macro that
writes both halves for one arity, and a recursive one that calls it for every
prefix of a list of names, as in Chapter 13:

```rust
{{#include ../../code/tupled/src/function.rs:arity}}
```

With the arities out of the way, a handler needs a single impl
(`code/tupled/src/handler.rs`):

```rust
{{#include ../../code/tupled/src/handler.rs:handler}}
```

`Handler` adds no power: it is a name for three bounds, and a place for a
message. The last `where` clause is the conversion of the result, and it fails
in its own words (`code/compile_fail/ch22_wrong_result.rs`):

```rust
{{#include ../../code/compile_fail/ch22_wrong_result.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch22_wrong_result.stderr:1:20}}
```

There is one more way to be wrong: too many arguments. With seventeen, no impl of
`Function` fits, and we are back to the message for the whole handler, with a line
that says which half failed (`code/compile_fail/ch22_too_many_arguments.rs`):

```text
{{#include ../../code/compile_fail/ch22_too_many_arguments.stderr:1:7}}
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
{{#include ../../code/tupled/src/handler.rs:from_context}}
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
{{#include ../../code/tupled/tests/handlers.rs:borrowing}}
```

`Word<'a>` borrows the text that `Line<'a>` borrows, and not `Line` itself. That
covers parsers and protocol decoders, where the data outlives the call.

**Decision 10: `Result<T, C::Output>` is an extractor, and `Option<T>` is not.**
The first is one impl:

```rust
{{#include ../../code/tupled/src/handler.rs:result}}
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
{{#include ../../code/examples/ch22_clones.rs:clones}}
```

Predict the two numbers, then look:

```text
{{#include ../../code/output/ch22_clones.txt}}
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
{{#include ../../code/compile_fail/ch22_changes_a_capture.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch22_changes_a_capture.stderr:1:9}}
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
{{#include ../../code/tupled/src/endpoint.rs:endpoint}}
```

`Endpoint<C>` is `Handler<C, Args>` without the tag. A small struct makes one
from the other:

```rust
{{#include ../../code/tupled/src/endpoint.rs:bind}}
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
{{#include ../../code/tupled/tests/handlers.rs:auto_traits}}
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
{{#include ../../code/tupled/src/lib.rs:private}}
```

and the traits have a hidden method `__seal(&self) -> private::Seal`. A user who
tries to implement `Function` meets this (`code/compile_fail/ch22_sealed.rs`):

```rust
{{#include ../../code/compile_fail/ch22_sealed.rs:implementation}}
```

```text
{{#include ../../code/compile_fail/ch22_sealed.stderr}}
```

The help is generous and suggests a line to add. A user who follows it learns the
rest, as the next program does (`code/compile_fail/ch22_sealed_by_name.rs`):

```text
{{#include ../../code/compile_fail/ch22_sealed_by_name.stderr}}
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
{{#include ../../code/examples/ch22_async.rs:reply}}
```

Now async functions are handlers, without a word from us:

```rust
{{#include ../../code/examples/ch22_async.rs:handlers}}
```

```rust
{{#include ../../code/examples/ch22_async.rs:main}}
```

```text
{{#include ../../code/output/ch22_async.txt}}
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
{{#include ../../code/tupled/examples/shapes.rs:set}}
```

In `overload-lab`, `area` was a unit struct. In `tupled` it is two things
(`code/tupled/src/macros.rs`):

```rust
{{#include ../../code/tupled/src/macros.rs:overload}}
```

The macro defines a type `area`, which has the clauses, and a constant `area`,
of type `Set<area>`. Types and values live in different namespaces, so both can
have the name, and `use shapes::area;` imports both. `Set` is a struct of our
crate (`code/tupled/src/set.rs`):

```rust
{{#include ../../code/tupled/src/set.rs:set}}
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
{{#include ../../code/compile_fail/ch22_name_is_a_constant.rs:shadow}}
```

What does `let area = ..` do, when a constant `area` is in scope?

```text
{{#include ../../code/compile_fail/ch22_name_is_a_constant.stderr}}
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
{{#include ../../code/tupled/src/macros.rs:call}}
```

Chapter 12's `ov!` accepted `shape.scale(k)` and not `self.shape.scale(k)`,
which in real programs is the common case. The third rule takes any number of
segments. The second rule, `call!((shapes::area)(a))`, exists because a path
followed by arguments is already taken, by associated functions such as
`Shape::new(a)`. A macro sees tokens and cannot tell a set from a type.

The set is as informative as the handlers when a call is wrong
(`code/compile_fail/ch22_no_clause.rs`):

```rust
{{#include ../../code/compile_fail/ch22_no_clause.rs:call}}
```

```text
{{#include ../../code/compile_fail/ch22_no_clause.stderr:1:33}}
```

The headline has the arguments, and the last block has the signatures that
exist. This is the list that a C++ compiler prints as "candidates".

### Methods

`#[overloads]` does the same for methods, and has moved from `overload-macros`
to `tupled-macros` with a list of repairs:

```rust
{{#include ../../code/tupled/examples/shapes.rs:methods}}
```

Chapter 12 made a point that a library author should take to heart: where an
error points is the macro author's choice. The attribute in `overload-macros`
accepted some methods that could not work, and let the compiler complain about
the generated impl. A user should never have to read generated code. So:

**Decision 20: a macro reports mistakes in the user's words, at the user's
code.** Two clauses with the same argument types cannot coexist
(`code/compile_fail/ch22_conflicting_clauses.rs`):

```rust
{{#include ../../code/compile_fail/ch22_conflicting_clauses.rs:clauses}}
```

```text
{{#include ../../code/compile_fail/ch22_conflicting_clauses.stderr}}
```

This is the compiler's own error, E0119, and its two labels end at the names of
the two methods. They do because the macro gives the header of each generated
impl the *span* of the method's name. With default spans, both labels were on
the attribute, which helps nobody who has twelve clauses.

Other mistakes would surface as nonsense, and the macro catches them first
(`code/compile_fail/ch22_borrowed_output.rs`):

```rust
{{#include ../../code/compile_fail/ch22_borrowed_output.rs:clauses}}
```

```text
{{#include ../../code/compile_fail/ch22_borrowed_output.stderr}}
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
{{#include ../../code/compile_fail/ch22_invalid_condition.rs:clauses}}
```

only the compiler's own message is left:

```text
{{#include ../../code/compile_fail/ch22_invalid_condition.stderr}}
```

The fourth trap is a condition that disappears. Two clauses may have a `#[must_use]`, and
the method can have only one, so the macro chooses. If one of them has no condition, the
choice is easy. But what happens to the other one? In this block, somebody meant `unix`:

```rust
{{#include ../../code/compile_fail/ch22_misspelled_condition.rs:clauses}}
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
{{#include ../../code/compile_fail/ch22_misspelled_condition.stderr}}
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
