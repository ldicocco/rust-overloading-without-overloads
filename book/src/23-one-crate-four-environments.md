# One Crate, Four Environments

A lamp has a microcontroller with 32 kilobytes of memory. It receives commands
of a few bytes over a wire: switch on, set a brightness, report. There is no
operating system, no heap, no threads. The commands have different arguments,
and the firmware is a `match` with a long arm for each. It is the same shape as
the chat bot of Chapter 22, and as a web server's routes.

Can the same crate serve both? Not if it boxes every handler, as each framework
in this book has done so far. And not if it says `std` anywhere.

This chapter makes `tupled` work in four environments: an ordinary program; a
program with a heap and without an operating system; one without a heap; and, as
an extra, a program built with a nightly compiler, where an overload set can be
called like a function. One source, one version, and features to choose from. We
will meet a few traps on the way, and the numbered decisions continue from
Chapter 22.

**In this chapter you will learn:**
- what `core`, `alloc` and `std` are, and what the attribute `#![no_std]` really
  does
- how to forget a handler's type without a box, and keep a table of handlers in
  a `static`
- how to prove that code does not allocate
- what a Cargo feature may do and what it must never do
- why a crate can need `alloc` and still not have `Arc`
- how to offer nightly-only syntax from a crate that compiles on stable
- how to choose a minimum Rust version, and when a new release is a reason to
  raise it
- how to check all combinations without checking them by hand

## Three libraries

What you call the standard library is three crates stacked on top of each other.
`core` needs nothing but a processor: `Option`, iterators, slices, traits,
formatting. `alloc` needs a heap and adds `Box`, `Vec`, `String`, `Rc`, `Arc`
and `BTreeMap`. `std` needs an operating system and adds files, threads,
sockets, `HashMap` and `println!`. It also re-exports the other two, which is
why you rarely see their names.

`#![no_std]` at the top of a crate means one thing: do not link `std`, and take
the prelude from `core`. Let us see what that feels like
(`code/compile_fail/ch23_std_in_no_std.rs`):

```rust
{{#include ../../code/compile_fail/ch23_std_in_no_std.rs:code}}
```

```text
{{#include ../../code/compile_fail/ch23_std_in_no_std.stderr}}
```

The name `std` is unknown, and the compiler knows that `core` has the same
function. Most of `no_std` programming is this replacement. What remains are the things that
need a heap, as in the next program (`code/compile_fail/ch23_vec_in_no_std.rs`):

```rust
{{#include ../../code/compile_fail/ch23_vec_in_no_std.rs:code}}
```

```text
{{#include ../../code/compile_fail/ch23_vec_in_no_std.stderr}}
```

`Vec` and `vec!` are not in the prelude any more. A crate that wants them writes
`extern crate alloc;` and says `alloc::vec::Vec`. That line is a requirement on
every program that uses the crate: it must have a global allocator.

Now look at `tupled` through these glasses. The traits, the tuples, `bind`,
`Overload` and `Set` are pure `core`. The only thing in Chapter 22 that needs a
heap is a boxed endpoint. And nothing at all needs an operating system.

**Decision 22: the crate is always `no_std`, and there is no `std` feature.**
Many crates have one, on by default, because they have something to add when
`std` is there: an impl for `HashMap`, an error that wraps an I/O error. We have
nothing. A feature that changes nothing is a question that every user must
answer for no benefit. If a reason appears, adding a feature is a compatible
change.

The top of `code/tupled/src/lib.rs`:

```rust
{{#include ../../code/tupled/src/lib.rs:attributes}}
```

A program with `std` can use a `no_std` crate like any other. `#![no_std]` says
what the crate needs, and not where it may be used.

**Decision 23: no `unsafe` code, enforced with `forbid`.** The mechanism does
not need any, and embedded projects are often audited. `forbid` cannot be
overridden by an `allow` further down, and it is a line that a reviewer can
verify in a second. We first put the lint into `Cargo.toml`, where it applied to
the examples as well. One example below implements an allocator, which cannot be
done without `unsafe`. The promise is about the library, so the attribute
belongs in the library.

## A table without a heap

Chapter 7 introduced type erasure with a box, and a box is an allocation. But
the erasure is not done by the box. It is done by `dyn`, and a trait object can
stand behind any pointer. `&dyn Endpoint<C>` is as erased as
`Box<dyn Endpoint<C>>`. Something else must own the endpoint, that is all, and
what owns things forever is a `static`.

Here is the device (`code/tupled/examples/no_alloc.rs`). A frame has four bytes:
a command, and its arguments. Extractors read the arguments one by one, so the
context is an iterator over them, and an array's iterator needs no heap.

```rust
{{#include ../../code/tupled/examples/no_alloc.rs:device}}
```

The output, `Action`, is an enum without a `String` in it. `Channel` shows a
pattern worth stealing: an extractor built from another extractor, which adds a
check. A handler that takes a `Channel` cannot see a channel that does not
exist.

And here is the table:

```rust
{{#include ../../code/tupled/examples/no_alloc.rs:table}}
```

Read the type of `COMMANDS` from the inside. `bind(led)` is a
`Bound<Frame, fn item, (Byte,)>`, a type that nobody wants to write.
`&bind(led)` borrows it, and since it is a constant expression in a `static`,
the compiler places the value in static memory and gives the borrow the lifetime
`'static`. The coercion to `&dyn Endpoint<Frame>` forgets the type. Three
handlers with three signatures have become an array.

**Decision 24: `bind` is a `const fn` and does not allocate.** This is the
reason for two decisions of Chapter 22. Handlers are `Fn`, since a `static` can
only be used through a shared reference; with `FnOnce + Clone`, there would have
to be a clone and a place to put it. And `Bound` has only the handler and a
`PhantomData` in it, so constructing one is something the compiler can do. Boxes
are one way to own an endpoint, on top of this, and not the foundation.

What is `+ Sync` doing in the type? Leave it out
(`code/compile_fail/ch23_table_without_sync.rs`):

```rust
{{#include ../../code/compile_fail/ch23_table_without_sync.rs:code}}
```

```text
{{#include ../../code/compile_fail/ch23_table_without_sync.stderr}}
```

A `static` is visible to all threads, so its type must be `Sync`. `dyn Endpoint`
has forgotten everything about the handler except the trait, including whether
it is `Sync`. So the type must say it. We could have made `Sync` a supertrait of
`Endpoint`, and a program with one thread would then be unable to have a handler
that holds an `Rc`. The bound belongs where the sharing happens.

### Proving it

Does calling a handler allocate? We believe not. A belief about a library's
behavior should be a test, and there is a direct one: replace the allocator by
one that counts.

```rust
{{#include ../../code/tupled/examples/no_alloc.rs:allocator}}
```

```rust
{{#include ../../code/tupled/examples/no_alloc.rs:main}}
```

The example runs on your computer, so it may use `println!`, which allocates as
it likes. Only the line between the two readings counts. What do the frames
`[2, 9, 128, 0]` and `[7, 0, 0, 0]` give?

```text
{{#include ../../code/output/tupled_no_alloc.txt}}
```

Channel 9 does not exist, and command 7 is not in the table. And five calls
through a trait object, with extraction, allocated nothing.

## With a heap

An ordinary program wants to own its handlers, put them in a map, and let them
capture a `String`. That needs a box:

```rust
{{#include ../../code/tupled/src/endpoint.rs:boxed}}
```

**Decision 25: boxes are behind a feature `alloc`, which is on by default.**
Behind a feature, because a program without a heap cannot link `alloc`. On by
default, because most programs have a heap, and a newcomer who runs
`cargo add tupled` and copies the first example should not meet an error about a
feature. The price is paid by the embedded user, who writes
`default-features = false`, and who is used to doing so. It is also paid by
*libraries* that depend on us: if one of them forgets that line, its users get
`alloc` whether they want it or not. The README shows the line for this reason.

What does the user see who forgets the feature? The compiler has become good at
this (`code/compile_fail/ch23_boxed_without_alloc.rs`, compiled against a
`tupled` without features):

```text
{{#include ../../code/compile_fail/ch23_boxed_without_alloc.stderr}}
```

It found the item that was configured out, and names the feature.

**Decision 26: `BoxEndpoint` is `Send + Sync`.** A type alias has to choose. A
map of handlers in a server is shared between threads, and the error for a
missing `Send` appears far from its cause, for example at a `thread::spawn`.
With the bound in `boxed`, it appears at the handler. Whoever wants an `Rc` in a
handler writes `Box::new(bind(f))` and `Box<dyn Endpoint<C>>`, as the
documentation says, and Exercise 3 tries it. The two-line way out made it easy
to choose the stricter default.

With `alloc`, the smart pointers forward to what they point to, so a box or an
`Rc` of an endpoint is an endpoint, and wrappers like `Retry<E>` accept them:

```rust
{{#include ../../code/tupled/src/endpoint.rs:forward}}
```

There is one attribute too many in this list. That is a story.

### A heap is not enough for `Arc`

The first version had one `#[cfg(feature = "alloc")]` for all three pointers,
and every test passed. Then we compiled the crate for the processor of a small
microcontroller, a Cortex-M0, whose target is called `thumbv6m-none-eabi`. This
is the essence of what happened
(`code/compile_fail/ch23_arc_without_atomics.rs`):

```rust
{{#include ../../code/compile_fail/ch23_arc_without_atomics.rs:code}}
```

```text
{{#include ../../code/compile_fail/ch23_arc_without_atomics.stderr}}
```

`alloc` exists on this target, and its module `sync` does not. `Arc` counts its
owners with an atomic read-modify-write instruction, and this processor has
none. Look at the note: it quotes the line of the standard library with the real
condition, `target_has_atomic = "ptr"`. The label under it, "gated behind the
`ptr` feature", is a misreading by the compiler, which took the condition for a
Cargo feature. You will not find such a feature. When a label and the quoted
source disagree, believe the source.

**Decision 27: what depends on the hardware follows the target, and not a
feature.** We could have added a feature `arc`. But whether the processor has
the instruction is not the user's choice, and the compiler knows. So the impl
has the same condition as `Arc` itself, and nobody has to set anything.

The lesson is about testing. `cargo test` runs on your computer, which has
everything. A crate that claims to work without something must be *built*
somewhere that lacks it.

## A user without an operating system

**Decision 28: the repository contains a bare-metal user of the crate, and
builds it for a real target.** `code/tupled/bare-metal/` is a small library that
is never published. It is `#![no_std]`, depends on `tupled` with
`default-features = false`, and does what firmware does:

```rust
{{#include ../../code/tupled/bare-metal/src/lib.rs:firmware}}
```

Why not only build `tupled` itself for that target? Because it is almost
entirely generic. Generic code is checked when the crate is built, and machine
code is generated when someone uses it with concrete types. The function
`answer` is not generic and is exported, so building this crate forces the
compiler to generate the code of the handlers, for a processor without an
operating system.

And why not build for your own computer with `#![no_std]`? Because a dependency
that links `std` by accident would go unnoticed there. On `thumbv6m-none-eabi`,
there is no `std` to link (`code/compile_fail/ch23_std_on_bare_metal.rs` is a
library that lacks the attribute):

```text
{{#include ../../code/compile_fail/ch23_std_on_bare_metal.stderr:1:4}}
```

This target is the strictest of the common ones: no `std`, no compare-and-swap,
32 bits. What works there works on the larger ones.

## Features only add

Cargo builds a dependency once per program, with the *union* of the features
that anyone asked for. If your crate uses `tupled` with no features and another
dependency of the same program enables `alloc`, then your crate is compiled
against a `tupled` with `alloc`. You were not asked.

So consider this library. It has a feature `compact` that makes identifiers smaller,
and a user (`code/compile_fail/ch23_feature_changes_a_type.rs`):

```rust
{{#include ../../code/compile_fail/ch23_feature_changes_a_type.rs:library}}
```

Without the feature, this compiles. Now somebody else in the program enables it:

```text
{{#include ../../code/compile_fail/ch23_feature_changes_a_type.stderr}}
```

`caller` is broken by a line in a manifest that its author never saw. The rule
that follows is the most important one about features: turning one on may add
items, and may not change or remove any.

**Decision 29: every feature of `tupled` only adds.** `alloc` adds two items and
three impls. `macros` adds an attribute. `nightly` adds impls. None changes a
signature or a bound. This is also why there is no feature `no_std` or `sync`: a
feature that takes something away, or adds a `Send` bound, breaks whoever did
not ask for it.

One case deserves a second look. *Impls* that a feature adds can break code too,
when they overlap with a user's (Chapter 6). The feature `alloc` adds
`impl Endpoint<C> for Box<E>` for every endpoint `E`. May a user without the
feature write `impl Endpoint<TheirContext> for Box<TheirType>`? The orphan rule
allows it, and we tried it. If `TheirType` is not an endpoint itself, the two
impls coexist, because the compiler can see that ours does not apply. If it is
one, and somebody turns the feature on, the result is E0119. That program has an
endpoint, and a box of it that behaves differently. We know of no reason to
write one, and accept the risk.

**Decision 30: `#[overloads]` is behind a feature `macros`, also on by
default.** A procedural macro is a program that is compiled for your computer
and run by the compiler. It never reaches the device, so size is not the issue.
Build time is, and the principle that some projects have of not running other
people's code during a build. `overload!` and `call!` are declarative macros and
are always there.

## Call syntax, for those on nightly

Chapter 18 showed the unstable way to real call syntax: implement the `Fn`
traits for a type, once per argument tuple. Then `area(2.0, 5.0)` is a call of
an overload set, with no macro. Could a stable crate offer this to its nightly
users?

The obvious plan is to let `overload!` write those impls when a feature is on.
Here is that idea in miniature (`code/compile_fail/ch23_fn_impl_on_stable.rs`):

```rust
{{#include ../../code/compile_fail/ch23_fn_impl_on_stable.rs:macro_rules}}
```

```text
{{#include ../../code/compile_fail/ch23_fn_impl_on_stable.stderr:40:54}}
```

This is the last of four errors, all of the same kind; the rest is omitted. On
stable, that is expected. On nightly it is *still* an error, because a macro
expands in the user's crate, and unstable features are enabled per crate. Every
user would have to write `#![feature(unboxed_closures, fn_traits)]`. The
standard library's own macros do unstable things in your crate all the time, by
way of an attribute called `allow_internal_unstable`. We tried it. It is itself
unstable, which would be acceptable here, but it does not cover handwritten
impls of the `Fn` traits: the same E0183 remained.

So the impl must not be in the user's crate. It must be in ours, which can
enable what it likes. And an impl in our crate must be for a type of our crate.
This is why `area` is a `Set<area>`, and not an `area`. The file
`code/tupled/src/nightly.rs` contains the whole feature:

```rust
{{#include ../../code/tupled/src/nightly.rs:impls}}
```

Each impl covers all sets at once. For every tuple that `S` has a clause for,
`Set<S>` is a function of those arguments. The example
`code/tupled/examples/call_syntax.rs` uses it, and enables no unstable feature
itself:

```rust
{{#include ../../code/tupled/examples/call_syntax.rs:calls}}
```

With a nightly compiler and `--features nightly`, it prints:

```text
{{#include ../../code/output/ch23_call_syntax.txt}}
```

Look at the end of `main`. `map(area)` passes the overload set to the standard
library, which wants an `FnMut(f64) -> B`, and the compiler picks the clause.
The macro has disappeared, and the title of this book has become slightly wrong.

**Decision 31: call syntax is a feature `nightly`, off by default, and exempt
from our version promises.** Off, because on a stable compiler it does not
build. Exempt, because the `Fn` traits may change in any nightly, and then this
feature must change in a patch release. The README and the changelog both say
so. Nothing on stable depends on it: `call!(area(3.0))` works everywhere, and a
crate that uses `call!` does not care whether the feature is on. That is
Decision 29 again.

The alternative was to detect the compiler in a build script and turn the impls
on automatically. Some crates do that, and break when a nightly changes under a
user who never asked for anything unstable. An unstable feature should be
something you type.

## The oldest compiler

The manifest says `rust-version = "1.94"`. With an older compiler, Cargo refuses
with a clear message; without the line, users get a syntax error in somebody
else's code. How do you choose the number?

It is the answer to two questions. What is the oldest version that the code
*needs*? And what do newer versions offer that is worth losing users for?

**Decision 32: the minimum supported Rust version is the oldest one that has what the
code uses, it is tested, and raising it is a minor release.** Changes of the minimum are
announced in the changelog. Treating them as minor releases is what the Cargo book
recommends, and Cargo's resolver can choose an older version of a crate for an older
compiler.

Version 0.1.0 of the crate said 1.85, the first version with edition 2024, which this
book uses throughout. The code we moved over from the book needed one change to get
there: the `if let` chains in the macro, stable since 1.88, became `match` expressions.

Then came a test of the policy. While we were writing this chapter, on 24
December 2026, Rust 1.101 was released. It is always tempting to require the
newest version, so we went through the release notes with the second question in
mind:

| New in Rust 1.101 | For `tupled`? |
|---|---|
| `SyncView`, shares a value that is not `Sync` | no: it gives access only through `&mut`, and endpoints are called through `&self` |
| `DebugStruct::field_with` | no: `format_args!` does the same for our one use, in every version |
| `#[optimize(size)]` per function | no: whoever builds the firmware sets this for the program |
| Cargo's `trim-paths` | no: it is a setting of the final program |
| `Fn` for safe functions of any ABI | yes, and it needs nothing from us |

The last line is the interesting one. Until 1.100, an `extern "C" fn` did not
implement the `Fn` traits, and `bind` rejected it: "is not a handler". With
1.101 it does implement them, so our blanket impl applies, and the same source
of `tupled` accepts one more kind of function. We compiled a small program with
both versions to be sure. Users on 1.101 have the improvement, and users of older
versions lose nothing. **We did not raise the version to 1.101.** The minimum is about
what the crate uses, and not about what is new.

And yet the number went up in the next release. The macro had to learn about attributes
with conditions (Chapter 22), its code grew, and we missed what we had given up:

| Used by the macro of 0.2.0 | Stable since |
|---|---|
| `if let` chains: a pattern and a condition in one `if` | 1.88 |
| `slice::as_chunks`: a list of tokens as pairs, `#` and `[..]` | 1.88 |
| `TokenStream::extend` with a `Group` | 1.92 |
| `slice::array_windows`: neighbors as a pattern, instead of `pair[0]` and `pair[1]` | 1.94 |

None of these is necessary. They make the code shorter and take out indexing, and for
that alone we would not turn anyone away. But the second question is about losing users,
and crates.io showed that 0.1.0 had not been downloaded once. The price of raising the
minimum was zero, and will never be that low again. So 0.2.0 needs Rust 1.94, the first
version with everything in the table, and not one more: `str::trim_prefix`, stable since
1.100, would have simplified a single line. The same questions can have another answer
when the circumstances change, and the next time there may be users to ask.

An application is different: it has one compiler, chosen by its authors, and may
use everything in it. The other code of this book is pinned to an exact version
for another reason, its diagnostics.

A number in a manifest is a claim, and it goes stale when someone uses a method
that is newer. So `check.sh` runs the tests with exactly that toolchain.

## Checking what we promised

Count the promises. Three features that can be on or off, a processor without an
operating system, an old compiler, a nightly compiler, documentation that
builds. Nobody checks this by hand twice.

**Decision 33: one script checks everything, and continuous integration runs the
same script.** The steps of `code/tupled/check.sh`:

```sh
{{#include ../../code/tupled/check.sh:steps}}
```

- `lint` treats warnings as errors, for the code and for the documentation. A
  broken link in a doc comment is a warning of rustdoc.
- `test` runs the tests with each combination of the two stable features. With
  three or four features, all combinations are still affordable. Beyond that, a
  tool such as `cargo-hack` generates them, or you check each feature alone and
  all together.
- `bare` builds the firmware, then the library with `alloc` and with both
  features, for the microcontroller. Building the library with `alloc` found the
  problem with `Arc`.
- `msrv` and `nightly` run the tests with the other two compilers. `nightly`
  also builds the documentation in the way docs.rs does.
- `package` is the subject of the next chapter.

We chose a shell script instead of a list of commands in the CI configuration,
because a contributor can run it before they push. In the workflow, each step is
a job of its own, so they run at the same time, and a red mark says which
promise is broken. The `nightly` job is allowed to fail: a change in the
compiler should tell us something, and should not block a fix for everybody
else.

## Common confusions

- **"`#![no_std]` crates are for embedded programs only."** They work
  everywhere. The attribute lists what the crate needs, and the answer is
  "less".
- **"Without `alloc` there are no trait objects."** `dyn` needs a pointer, and
  `&` is one. A box is needed only when nobody else can own the value.
- **"I test with `--no-default-features`, so the crate is `no_std`."** That
  tests that the code compiles without your features. On a computer with `std`,
  a dependency that links `std` goes unnoticed. Build for a target that has
  none.
- **"A feature can switch between two behaviors."** Features are merged over the
  whole program. If two dependencies want different behaviors, both get the same
  one. Use a type parameter or a second function.
- **"A low minimum version keeps users from new features of Rust."** It
  restricts what *the crate's* source may use. Its users can have the newest
  compiler, and as `extern "C"` functions show, may even get more from the crate
  with it.

## Summary

- `core` needs a processor, `alloc` a heap, `std` an operating system.
  `#![no_std]` takes `std` away, and `extern crate alloc` brings the heap back.
- Erasure comes from `dyn`, not from `Box`. With a `const fn bind` and `Fn`
  handlers, a table of handlers of different signatures is a `static`.
- A counting allocator turns "does not allocate" into a test.
- Boxes and the attribute macro are features, on by default. Features may only
  add, because Cargo merges them.
- Hardware differences follow `cfg(target_has_atomic)`, not a feature. They were
  found by building for hardware that is different.
- Nightly call syntax works without unstable features in the user's crate,
  because the impls are for the crate's own `Set<S>`. It is off by default, and
  exempt from version promises.
- The minimum Rust version is what the crate needs. A new release is a reason to
  raise it only if it offers something that is worth the users you lose. Ours went from
  1.85 to 1.94 while there was nobody to lose.
- What the README promises, a script checks.

## Exercises

1. **Predict the message.** Run `cargo run --example bot --no-default-features`
   in `code/tupled/`. The bot uses `boxed`. Is the message about a missing
   function? Find the lines of `Cargo.toml` that decide this, and say what would
   happen without them.
   *Hint:* the section `[[example]]`.
2. **Text without a heap.** Write an output type `Text` that holds up to 16
   bytes of text, implements `core::fmt::Write`, and can be made from anything
   that implements `Display`. Use it in a `static` table with a handler that
   returns a number and one that returns a `&'static str`.
   *Hint:* `From<T>` for all `T: Display` is allowed as long as `Text` itself is
   not `Display`. Why?
3. **An `Rc` in a handler.** `boxed(move || names.len())` is rejected when
   `names` is an `Rc<Vec<&str>>`. Which two bounds fail, and at which line does
   the compiler point? Write the version that works on one thread.
   *Hint:* `BoxEndpoint` is only an alias.
4. **Good and bad features.** Which of these could be a feature of `tupled`, and
   why? (a) `tracing`, which logs every call; (b) `send`, which adds
   `Send + Sync` to `Endpoint`; (c) `arity-32`, which raises the limit; (d)
   `serde`, which adds an extractor for the user's types.
   *Hint:* imagine two crates in one program, one that asks for the feature and
   one that has never heard of it.
5. **Would you raise it?** Suppose a future version of Rust stabilizes the `Fn`
   traits. What would you change in `tupled`, in which version, and what would
   happen to `rust-version`?
   *Hint:* there are users of the feature `nightly`, users of `call!`, and users
   with an old compiler.
