# Pitfalls, Diagnostics and Design Guidelines

You have built the pattern, taken two frameworks apart and packaged the
mechanism into macros. This last chapter is about living with it: what goes
wrong when you use a library built this way, how to make the compiler tell you
*what* went wrong, how to design such a library so that its users have an
easier time, and what the language may offer in the future.

Start with the error that every user of axum meets sooner or later. A handler
that updates a note takes four arguments; one of them is wrong. Here is the
whole error, from mini-axum, which reproduces axum's shape faithfully:

```text
{{#include ../../code/compile_fail/ch18_which_argument.stderr}}
```

Which argument is wrong? The message does not say. It names the function's
type, abbreviated (`State<_>`, `-> _`), says that the type does not implement
`Handler<_, _>`, attaches a note that lists every rule a handler must follow,
and adds that the full type name was written to a file. All of it is true, and
none of it points at the culprit. The first section of this chapter is a
checklist for exactly this situation, one item per failure, each with a program
that shows the failure and its fix. The rest of the chapter explains why the
compiler is so terse here, what library authors can do about it, and how to
decide whether a library should use the pattern at all.

**In this chapter you will learn:**
- how to find the argument that makes a function "not a handler", with a few
  one-line assertion helpers and with a `debug_handler!` macro you will write
- what the compiler means by long type names, ambiguous markers (E0283),
  closures that "need type annotations", and handlers that capture borrows
  (E0597)
- why handlers must be `Clone`, owned and `'static`, and the idiomatic fixes
- why the compiler explains a failed bound in detail when one impl could apply,
  and says almost nothing when one impl per arity could
- how `#[diagnostic::on_unimplemented]` (Rust 1.78) and
  `#[diagnostic::do_not_recommend]` (Rust 1.85) change those messages, shown with
  and without
- when the pattern is worth its cost, and what to keep stable once you publish
  it
- what nightly Rust offers today (overloaded call syntax, specialization) and
  what it does not (variadic generics)

## A debugging checklist

### 1. Which argument is wrong?

Here is the handler from the opening (`code/compile_fail/ch18_which_argument.rs`):

```rust
{{#include ../../code/compile_fail/ch18_which_argument.rs:handler}}
```

You can probably spot it: `version: u32`. A `u32` is not an extractor; it was
meant to be part of the query string. But in a real handler with seven
arguments and custom types, spotting is not a method. The method is to stop
asking the compiler the big question ("is this function a handler?") and ask
small ones ("is this type an extractor here?"), one per argument. A generic
function with the right bound and an empty body is such a question
(`code/examples/ch18_assert_extractor.rs`):

```rust
{{#include ../../code/examples/ch18_assert_extractor.rs:helpers}}
```

Each helper compiles only when its bound holds. Calling one per argument, in a
function that is never run, turns a handler into a list of independent checks.
For the correct version of the handler (the last argument is the body):

```rust
{{#include ../../code/examples/ch18_assert_extractor.rs:handler}}
```

```rust
{{#include ../../code/examples/ch18_assert_extractor.rs:checks}}
```

The function is never called (hence the `#[allow(dead_code)]`); it exists to be
type-checked. The `_` in `assert_last::<String, AppState, _>` leaves the marker
to inference, which finds it the way `Handler` does: exactly one impl of
`FromRequest<AppState, M>` applies to `String`. The last check calls the handler
with dummy arguments, only to obtain its future and ask whether it is `Send`;
Chapter 9 showed why that question deserves its own check. The program runs,
and the handler works:

```text
{{#include ../../code/output/ch18_assert_extractor.txt}}
```

Now the same checks for the broken handler
(`code/compile_fail/ch18_assert_pinpoints.rs`):

```rust
{{#include ../../code/compile_fail/ch18_assert_pinpoints.rs:checks}}
```

```text
{{#include ../../code/compile_fail/ch18_assert_pinpoints.stderr}}
```

One error, and it is the right one. The first line names the type and the
missing trait: `u32: FromRequestParts<AppState>`. The caret is under `u32` in
the third check. The `help` lists the types that do implement
`FromRequestParts<S>`, which here is a short, useful menu, and the note shows
the bound that was not met. The other three checks passed silently, which is
information too: those three arguments are fine.

#### A `debug_handler!` macro

Writing four assertions by hand for every suspicious handler gets old. A macro
can write them for us: take the handler's definition, emit it unchanged, and
emit a never-called function with one check per argument. The checks follow the
handler rules: every argument but the last must be a parts extractor, the last
may be any extractor, the future must be `Send`, and its output must implement
`IntoResponse`. The whole macro is in `code/examples/ch18_debug_handler_macro.rs`;
here it is in pieces. First, the helpers it calls:

```rust
{{#include ../../code/examples/ch18_debug_handler_macro.rs:helpers}}
```

`__any::<T>()` produces a value of any type in code that never runs, so that
the macro can call the handler and get its future without real arguments. (Its
body is `unreachable!()`: calling it would panic, but nothing calls it.)

The rule "all but the last" needs to split the list of argument types, which a
recursive macro does one type at a time:

```rust
{{#include ../../code/examples/ch18_debug_handler_macro.rs:check_args}}
```

Getting the list of types out of `async fn name(pattern: Type, ...)` is the
interesting part. A natural first attempt matches each argument as a pattern
fragment followed by a colon and a type
(`code/compile_fail/ch18_pat_param_colon.rs`):

```rust
{{#include ../../code/compile_fail/ch18_pat_param_colon.rs:macro}}
```

```text
{{#include ../../code/compile_fail/ch18_pat_param_colon.stderr}}
```

macro_rules refuses to even define it. A fragment can only be followed by tokens
that cannot continue it, so that the parser always knows where it ends; the note
lists the tokens allowed after a pattern, and `:` is not among them. The way
around it is a *token
muncher*: a macro that consumes its input one token tree at a time and carries
what it has collected in its own arguments.

```rust
{{#include ../../code/examples/ch18_debug_handler_macro.rs:munch}}
```

Read the arms in order, as the macro engine tries them. The second and third
arms match only when the next token is a `:` followed by a type; they move the
type into the collected list and start a new pattern. The fourth arm takes any
other token and appends it to the current pattern. When no tokens are left, the
first arm emits the checks. Because macro_rules tries arms in order and a failed
match of a literal token (`:`) simply moves on to the next arm, the muncher sees
each colon at the right moment. Patterns such as `Path(id)` are one identifier
and one parenthesized group, two token trees, and the muncher never looks inside
them.

The macro itself is short:

```rust
{{#include ../../code/examples/ch18_debug_handler_macro.rs:debug_handler}}
```

It is used by wrapping the handler (this is a declarative macro, so it cannot be
an attribute):

```rust
{{#include ../../code/examples/ch18_debug_handler_macro.rs:usage}}
```

```text
{{#include ../../code/output/ch18_debug_handler_macro.txt}}
```

And for the broken handler, the macro produces the precise error, with the
caret on the argument in *your* code
(`code/compile_fail/ch18_debug_handler_catches.rs`):

```rust
{{#include ../../code/compile_fail/ch18_debug_handler_catches.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch18_debug_handler_catches.stderr}}
```

The span points at `u32` in `version: u32` because the macro passes the user's
own type tokens to `__assert_parts`, and a token keeps the location it came
from.

axum ships the real thing as an attribute, `#[debug_handler]`, in the
axum-macros crate (axum 0.8.9 depends on axum-macros 0.5.1 behind its `macros`
feature). It is a procedural macro, so it can parse the function properly, and
it checks more: in axum-macros 0.5.1, `src/debug_handler.rs` has checks for the
number of extractors (at most 16), for each argument's trait by position, for
the output's `IntoResponse`, for the order of inputs, and for the future being
`Send`, and it rejects borrowed arguments with "Handlers must only take owned
values". Its documentation adds that it "has no effect when compiled with the
release profile", so there is no reason not to leave it on a handler you are
working on.

### 2. Long type names

The opening error ended with two notes:

```text
{{#include ../../code/compile_fail/ch18_which_argument.stderr:17:18}}
```

When a type in a message is long (a function type with many arguments, a nested
tuple of markers), rustc abbreviates it in the message, prints the parts that
matter, and writes the full name to a file next to the build output. The second
note gives the alternative: run the compiler with `--verbose` (with Cargo,
`cargo build --verbose`) to see the full names in the message itself. The
abbreviations are the `_`s: `State<_>` in the first line of the error, against
`State<AppState>` in the label, and the return type `-> _` in both. (The file name shown in this
book's snapshots is normalized; yours will include a path and a hash.)

### 3. Type annotations needed (E0283)

An extractor type that is *both* a parts extractor and a body extractor gives
the last argument two possible markers (`code/compile_fail/ch18_ambiguous_extractor.rs`):

```rust
{{#include ../../code/compile_fail/ch18_ambiguous_extractor.rs:both}}
```

```text
{{#include ../../code/compile_fail/ch18_ambiguous_extractor.stderr}}
```

"Cannot infer type of the type parameter `T` declared on the function `get`"
is the tag. The note explains why: "multiple `impl`s satisfying
`ContentType: FromRequest<(), _>` found", one written above and one in
mini-axum, `impl<S, T> FromRequest<S, ViaParts> for T where T: FromRequestParts<S>`.
The marker `M` could be `ViaRequest` or `ViaParts`, both impls apply, and
inference by unique candidate has no unique candidate. The `help` suggests
writing the tag by hand, `get::<_, (M, ContentType), ()>`, with `M` replaced by
the marker you mean; that works, but the honest fix is to decide what the type
is. An extractor should implement one of the two traits; if you need both
behaviors, use two types. Chapter 8 met this error from axum's side, and
Chapter 16 explains the mechanism behind it.

### 4. Closures: full, owned parameter types

Closures are convenient handlers, but they are inferred differently from
functions. This one omits the type of its argument
(`code/compile_fail/ch18_closure_needs_types.rs`):

```rust
{{#include ../../code/compile_fail/ch18_closure_needs_types.rs:app}}
```

```text
{{#include ../../code/compile_fail/ch18_closure_needs_types.stderr}}
```

The compiler knows from the pattern that the argument is a `Path<_>`, and
nothing more. Normally a closure's parameter types come from the bound of the
function it is passed to: in `iter.map(|x| x + 1)`, the bound `F: FnMut(Item)`
tells the compiler the type of `x` (Chapter 5). But `get` has no `Fn` bound.
Its bound is `H: Handler<T, S>`, and `Handler` is implemented for many function
shapes; there is no single signature to take the parameter types from. The two
`note`s at the top show what the compiler knows about the unknown `_`: it must
be `Send` and implement `FromPath`, which leaves many candidates (`u32`,
`String`, `(String, u32)`, ...). The `help` at the end is the fix: write the
type, `|Path(id): Path<u32>|`.

The second closure pitfall is a *borrowed* parameter
(`code/compile_fail/ch18_borrowed_param.rs`):

```rust
{{#include ../../code/compile_fail/ch18_borrowed_param.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch18_borrowed_param.stderr}}
```

The function type in the message is `for<'a> fn(&'a Method) -> ..`: a function
that accepts a borrow of any lifetime. No handler impl matches, because
`&Method` is not an extractor, and it cannot be one: an extractor is a value
that the framework builds for this request and *gives* to the handler. There is
nothing that lives longer than the call for the argument to borrow from.
Extractors are owned. (This is one of the checks of axum's `#[debug_handler]`,
quoted above.)

That does not mean lifetimes are forbidden in parameter types. Bevy's
parameters carry lifetimes (`Res<'w, T>`), and closures with such parameters
work as systems, as long as the types are written
(`code/examples/ch18_closure_params.rs`):

```rust
{{#include ../../code/examples/ch18_closure_params.rs:bevy}}
```

```text
{{#include ../../code/output/ch18_closure_params.txt}}
```

The lifetimes elided in `Res<Score>` and `Query<&Position>` did not need to be
written: the compiler gave each closure a signature that works for whatever
lifetimes `run_system_once` passes, which is what the higher-ranked bound of
Chapter 11 requires. What the closures did need is their types.

### 5. Handlers must be `Clone`

A handler that shares a log of requests captures it in a closure. With a plain
`Mutex`, it is rejected (`code/compile_fail/ch18_non_clone_capture.rs`):

```rust
{{#include ../../code/compile_fail/ch18_non_clone_capture.rs:app}}
```

```text
{{#include ../../code/compile_fail/ch18_non_clone_capture.stderr}}
```

This time the tag in the label under the closure is complete,
`Handler<(ViaRequest, String), ()>` (the first line abbreviates the marker to
`_`, as in the opening error): the compiler found the arity and the marker. So
the arguments are fine, and the failing requirement is something else. The note
lists the usual suspects but not the culprit, because `Clone` is a supertrait of
`Handler`, not a rule about the arguments. Ask the specific question
(`code/compile_fail/ch18_non_clone_pinpoint.rs`):

```rust
{{#include ../../code/compile_fail/ch18_non_clone_pinpoint.rs:check}}
```

```text
{{#include ../../code/compile_fail/ch18_non_clone_pinpoint.stderr}}
```

"the trait bound `std::sync::Mutex<Vec<String>>: Clone` is not satisfied in
`{closure@..}`": a closure is `Clone` only when everything it captures is. The
`help` repeats the type of the capture that is not, and the first note names the
capture itself: "required because `log` is used within this closure", with the
caret on `log` in the closure's body.

> [!NOTE]
> Rust 1.99 worded that note "required because it's used within this closure"
> and pointed it at the whole closure, so you had to find the capture of type
> `Mutex<Vec<String>>` yourself. Rust 1.100 names the variable and points at
> its use.

Why must handlers be `Clone` at all? Look back at mini-axum's `HandlerService`
(Chapter 8): every request is handled by `self.handler.clone().call(req, ..)`.
`Handler::call` takes `self` by value, so that a handler can be an `FnOnce` and
move its captures into its future; the router keeps the original and consumes a
clone per request. For a closure that captures data, the clone must be cheap
and must share the data, which is exactly what `Arc` gives
(`code/examples/ch18_arc_capture.rs`):

```rust
{{#include ../../code/examples/ch18_arc_capture.rs:app}}
```

```text
{{#include ../../code/output/ch18_arc_capture.txt}}
```

Each clone of the `post` handler clones an `Arc`, a pointer and a count; the
`Mutex` and the vector are shared, so the `get` handler, which captured another
`Arc` to the same log, sees both lines. In a real axum application, shared data
usually goes in the state instead (`State<AppState>` with `Arc` fields inside),
for the same reason.

### 6. Handlers must be `'static`

A handler that borrows a local variable is rejected with a classic borrow error
(`code/compile_fail/ch18_captured_local_borrow.rs`):

```rust
{{#include ../../code/compile_fail/ch18_captured_local_borrow.rs:app}}
```

```text
{{#include ../../code/compile_fail/ch18_captured_local_borrow.stderr}}
```

Read the labels in order of the code: `motd` is declared; `&motd` is "borrowed
value does not live long enough"; the call to `get` is where the "argument
requires that `motd` is borrowed for `'static`"; and the closing brace is where
"`motd` dropped here while still borrowed". The last note finds the origin of
the `'static` requirement: the bound `H: Handler<T, S>`, because `Handler` has
`'static` as a supertrait. The router may keep the handler for the rest of the
program, so the handler may not borrow anything that will die sooner. Move owned
data in instead, or an `Arc` (Exercise 4).

### 7. `Send`

Chapter 9 covered it: a handler whose future holds a non-`Send` value across an
`.await` is rejected with the same terse message as everything else, and the
check `assert_send(handler(..))` (part of the helpers and of `debug_handler!`
above) names the value.

### 8. Too many arguments

mini-axum, like axum, supports at most 16 arguments
(`code/compile_fail/ch18_seventeen_arguments.rs`):

```rust
{{#include ../../code/compile_fail/ch18_seventeen_arguments.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch18_seventeen_arguments.stderr}}
```

Seventeen valid extractors, and the same error as for a bad one: there is
simply no impl with seventeen type parameters. The `on_unimplemented` note
mentions the limit, which is the best a library can do without a procedural
macro. The cure is rarely to raise the cap (Chapter 15 shows how to go past it,
trading it for the compiler's recursion limit).
A handler with that many arguments usually wants a *struct extractor*: one type
that implements `FromRequestParts` by extracting several things, and that
documents, by its name, what the handler needs. Fewer, wider extractors also
compile faster and give shorter error messages.

## Diagnostics you can control

### Why the compiler is so terse

The checklist kept running into the same wall: when a function is not a
handler, the compiler states the fact and stops. It is not always so. Here is
a tiny handler framework with *one* handler impl (for one argument) and an
`Option<T>` extractor (`code/compile_fail/ch18_one_candidate.rs`):

```rust
{{#include ../../code/compile_fail/ch18_one_candidate.rs:impls}}
```

And a function whose argument is an `Option<u32>`:

```rust
{{#include ../../code/compile_fail/ch18_one_candidate.rs:caller}}
```

```text
{{#include ../../code/compile_fail/ch18_one_candidate.stderr}}
```

This is the compiler at its most helpful. The headline is the *root cause*,
`u32: Extract`, and the notes walk outward from it: `Option<u32>` would
implement `Extract` if `u32` did (the impl of `Option<T>`, with the
"unsatisfied trait bound introduced here" label on `T: Extract`), and
`fn(Option<u32>) {show}` would implement `Handler<(Option<u32>,)>` if
`Option<u32>` were an extractor. Each "required for ... to implement ..." note
is one step of the proof search of Chapter 16, reported backwards.

Now the same framework with one impl per arity, as every real one has
(`code/compile_fail/ch18_many_arities.rs`), and a handler with a bad second
argument:

```rust
{{#include ../../code/compile_fail/ch18_many_arities.rs:caller}}
```

```text
{{#include ../../code/compile_fail/ch18_many_arities.stderr}}
```

The explanation is gone, and the tag is `_`. With one candidate impl, the
compiler can commit to it and report which of its conditions failed. With
several, it would have to choose which impl the user "meant" before explaining
why that one failed, and it does not guess. The arity-two impl is obviously the
intended one to a human (the function has two arguments), but to the trait
solver it is one candidate among four whose `where` clauses all fail. This is
the deep reason for the checklist above: the pattern's own structure, one impl
per arity, is what makes its errors terse.

Two attributes in the `#[diagnostic]` namespace let a library improve on this.
Both are hints: a compiler may ignore them, and they never change which programs
compile.

### `#[diagnostic::on_unimplemented]`

Stable since Rust 1.78 (the release notes: "Stabilize the `#[diagnostic]`
namespace and `#[diagnostic::on_unimplemented]` attribute"), it replaces parts
of the "trait not implemented" error with your text. Here is the same
framework's `Handler` with it (`code/compile_fail/ch18_on_unimplemented.rs`):

```rust
{{#include ../../code/compile_fail/ch18_on_unimplemented.rs:handler_trait}}
```

```text
{{#include ../../code/compile_fail/ch18_on_unimplemented.stderr}}
```

Compare with the previous snapshot. The headline is now the `message`, with
`{Self}` replaced by the function's type. The `label` replaced the text under
the caret. The `note` was added, and the compiler's own sentence ("the trait
`Handler<_>` is not implemented for ...") moved to a `help` line, so nothing
was lost. Besides `{Self}`, the strings may refer to the trait's generic
parameters by name (`{T}`), as overload-lab's `Overload` trait does with `{Args}`
(Chapter 12).

The attribute goes on the trait that appears in the failing bound. That is why
mini-axum and axum put it on `Handler` (axum 0.8.9's note says "Consider using
`#[axum::debug_handler]` to improve the error message"), and why axum also puts
it on the extractor traits: axum-core 0.5.6 attaches "Function argument is not a
valid axum extractor" to both `FromRequestParts` and `FromRequest`, where it
appears whenever an argument is checked on its own, as in `debug_handler`. The
limit is that the message cannot depend on *why* the trait is not implemented;
it can only list the possibilities, as the mini-axum note does.

### `#[diagnostic::do_not_recommend]`

Stable since Rust 1.85 (the release notes: "Stabilize
`#[diagnostic::do_not_recommend]`"), this attribute goes on an *impl* and tells
the compiler not to explain a failure through that impl. In the one-candidate
framework, put it on the `Option<T>` impl
(`code/compile_fail/ch18_with_do_not_recommend.rs`):

```rust
{{#include ../../code/compile_fail/ch18_with_do_not_recommend.rs:impls}}
```

```text
{{#include ../../code/compile_fail/ch18_with_do_not_recommend.stderr}}
```

The explanation now stops one step earlier, at `Option<u32>: Extract`, instead
of descending into the `Option` impl to `u32: Extract`. And the `help` that
listed the types implementing `Extract` no longer mentions `Option<T>`. Which
version is better depends on the impl. For an `Option` wrapper, the descent is
helpful (the real problem is `u32`); for a blanket impl whose conditions are an
implementation detail, it sends the reader into code they did not write.

axum uses the attribute in both ways. Its handler impls carry it (in axum
0.8.9, `src/handler/mod.rs`), and so does the `Option<T>` extractor impl in
axum-core 0.5.6, `src/extract/option.rs`, with this comment: "Compiler hint
just says that there is an impl for Option<T>, not mentioning the bounds, which
is not very helpful." mini-axum copies the handler impls' attribute, and you saw
the price in Chapter 9: a handler whose future was not `Send` produced an error
with no mention of `Send`. A library author trades explanations that may
mislead for silences that may puzzle; the checklist is how users get the
explanation back.

The attributes cost nothing at run time and change nothing that compiles. The
framework with both of them (`code/examples/ch18_diagnostic_attributes.rs`)
runs exactly as it would without:

```rust
{{#include ../../code/examples/ch18_diagnostic_attributes.rs:attributes}}
```

```text
{{#include ../../code/output/ch18_diagnostic_attributes.txt}}
```

## Design guidelines

### When the pattern is worth it

The tuple-dispatch pattern buys one thing: a single entry point (`get`,
`add_systems`, `command`) that accepts functions of many shapes, where each
argument says what the function needs and the library supplies it. It is worth
its cost when:

- the set of argument kinds is **open**: users and other crates add their own
  extractors or parameters, and every handler can mix them freely;
- the entry point is used **often**, by many people, so that the ergonomics pay
  for the complexity many times over;
- the library can **use the signature**: Bevy reads each system's parameters to
  compute what the system touches and schedule systems in parallel
  (Chapter 17), which a plain callback API could not do.

It is not worth it when there are a few fixed signatures (a trait with one
method that takes a context struct is simpler and gives better errors), when the
set of commands is closed (an enum and a `match`), when the variation is in
optional arguments (a builder or `Default` with struct update, Chapter 3), or
when the variation is in syntax rather than types (a macro). The costs you take
on are the ones this chapter is about: terse diagnostics, the arity cap, longer
compile times (the compiler considers every arity's impl for every handler,
and generates each handler's machinery separately), and documentation that lists one impl
per arity (Chapter 13).

### Keep tags and markers private, and stable

Users never write tags, but tags are still part of your API. They appear in
error messages, in the bounds of any generic code users write around your entry
points (`fn route<H, T>(h: H) where H: Handler<T, S>`), and in the types of
values that store a handler before erasure. Two habits help. Put marker types in
a private module, so that nobody can name them: axum-core 0.5.6 declares
`ViaParts` and `ViaRequest` inside `mod private` in `src/extract/mod.rs`, and
axum's `IntoResponseHandler` marker lives in a `mod private` of
`src/handler/mod.rs`. And change the shape of a tag only in a breaking release,
since code that is generic over it may stop compiling.

### Adding an impl can break someone else's code

The pattern depends on inference by unique candidate: the compiler infers the
tag because exactly one impl applies. A new impl, even of a different marker,
can turn one candidate into two and make a call that used to compile ambiguous
(E0283), in a crate that did nothing wrong. Chapter 16 shows it happening
between two versions of a program. The practical rule for library authors:
adding a blanket impl, or an impl of an extractor trait for a type that already
implements another one, is a breaking change unless you can show the candidate
sets cannot overlap.

### Prefer few, wide extractors

Every argument of a handler is a type the compiler must check against two
traits and a marker, and a line of output when something fails. A struct that
extracts five related things is one argument. It keeps handlers under the arity
cap, makes errors shorter, and gives a name to a concept (`CurrentUser`,
`Pagination`) that the handler's signature would otherwise spell out piece by
piece.

## Beyond stable Rust

Three features would change this book's story. None is stable. What follows was
checked with the nightly compiler of 2026-12-22
(`rustc 1.103.0-nightly (7e1da703d 2026-12-22)`); the programs are shown as
written, not compiled by this book's harness, and their status may have changed
by the time you read this.

### Overloaded call syntax

On nightly, with the features `unboxed_closures` and `fn_traits`, a type can
implement the `Fn` traits directly, once per argument tuple. One value then
answers to several call shapes, with ordinary call syntax:

```rust,ignore
#![feature(unboxed_closures, fn_traits)]

/// One value, callable with two different argument lists.
struct Describe;

impl FnOnce<(i32,)> for Describe {
    type Output = String;
    extern "rust-call" fn call_once(self, args: (i32,)) -> String {
        self.call(args)
    }
}
impl FnMut<(i32,)> for Describe {
    extern "rust-call" fn call_mut(&mut self, args: (i32,)) -> String {
        self.call(args)
    }
}
impl Fn<(i32,)> for Describe {
    extern "rust-call" fn call(&self, (n,): (i32,)) -> String {
        format!("int {n}")
    }
}

// ... and the same three impls for the argument tuple (&str, usize):
//     fn call(&self, (s, n): (&str, usize)) -> String { format!("{s} repeated {n} times") }

fn main() {
    let describe = Describe;
    println!("{}", describe(42));      // int 42
    println!("{}", describe("ab", 3)); // ab repeated 3 times
}
```

With the second set of impls written out, this program compiled and printed
`int 42` and `ab repeated 3 times` on that nightly. It is a true overload set:
`describe(42)` and `describe("ab", 3)` are resolved by the compiler from the
argument tuple, exactly as `ov!(describe(..))` was in Chapter 12, but without
the macro. It also explains, once more, why the stable blanket impls of
Chapter 6 overlap: on nightly, one type *can* implement both `Fn(i32)` and
`Fn(&str, usize)`. The declarations in the standard library show where the
argument tuple lives: in rust-src for 1.100.1, `core/src/ops/function.rs`
declares `pub const trait FnOnce<Args: Tuple>`, and `Tuple`
(`core::marker::Tuple`) is itself unstable, behind the feature `tuple_trait`.

### Specialization

Chapter 4 used autoref to choose an implementation by the traits a type
implements. The unstable feature `specialization` does it directly: a blanket
impl marks its method `default`, and a more specific impl overrides it.

```rust,ignore
#![feature(specialization)]
use std::fmt::{Debug, Display};

trait Describe {
    fn describe(&self) -> String;
}
impl<T: Debug> Describe for T {
    default fn describe(&self) -> String {
        format!("{self:?} (Debug)")
    }
}
impl<T: Debug + Display> Describe for T {
    fn describe(&self) -> String {
        format!("{self} (Display)")
    }
}

fn main() {
    println!("{}", 42.describe());        // 42 (Display)
    println!("{}", vec![1, 2].describe()); // [1, 2] (Debug)
}
```

On the nightly checked, this compiled with a warning that "the feature
`specialization` is incomplete and may not be safe to use and/or cause compiler
crashes", and a suggestion to use `min_specialization` instead. The restricted
feature rejects this very program: with `min_specialization`, the second impl is
an error, "cannot specialize on trait `std::fmt::Display`". Specializing on
ordinary traits like `Display` is exactly the part that has proved hard to make
sound, which is why autoref specialization, a macro-level trick, is still what
libraries such as anyhow and clap use on stable Rust (Chapter 4).

### Variadic generics

The pattern's arity cap exists because Rust cannot quantify over a list of
types: there is no way to write one impl "for every tuple `(A1, .., An)`".
On the nightly checked, `#![feature(variadic_generics)]` is rejected with
E0635, "unknown feature": no such feature exists in the compiler, not even an
unstable one. The closest pieces are the unstable `Tuple` marker trait, which
lets a bound say "some tuple" without letting code take the tuple apart, and the
`fn_traits` machinery above. Until something more arrives, the macros of
Chapter 13 and the curried and HList encodings of Chapter 15 are the tools.

## The same problem in other languages

Other languages solve the problem this book is about with other means. The
summaries below are general descriptions, not verified with programs here; read
them as orientation, and check each language's documentation for details.

| Language | Mechanism | Compared with Rust |
|---|---|---|
| Java, C# | overloaded methods, chosen at compile time by argument types | one name, several definitions: exactly what Rust forbids (Chapter 1) |
| C++ | overload resolution, templates, variadic templates | variadic templates quantify over a list of types, which Rust's generics cannot |
| Haskell | type classes; `printf` works through an instance for function types | type classes are Rust's traits; `printf` recurses on the function arrow, like Chapter 15's currying |
| Swift | overloads plus a constraint-based type checker | overloads are resolved together with inference |
| Scala | implicits (givens in Scala 3) | type-directed search for instances, like trait resolution |
| Julia | multiple dispatch on run-time types | the choice happens when the program runs, not when it compiles |
| TypeScript | overload signatures for one implementation | overloading exists in the types only; the single body inspects its arguments |

Rust's position in this table is unusual: no overloaded names, no variadic
generics, no run-time dispatch by default, and yet, through traits, tuples and
tags, the same ergonomics as the languages that have them. That is what the
title of this book means.

## Common confusions

- **"The error says the function is not a handler, so the function is
  wrong."** Usually one argument is wrong, or a capture, or the future. Ask the
  narrower questions: one assertion per argument, `Clone`, `Send`.
- **"`on_unimplemented` can say which argument failed."** It cannot: its text is
  fixed per trait. It can list the rules and point to a debugging tool.
- **"`do_not_recommend` makes errors better."** It makes them shorter. Whether
  shorter is better depends on whether the hidden explanation would have helped.
- **"Closures should infer their argument types from `get`."** Closure
  parameter types come from an `Fn`-family bound. `get`'s bound is `Handler`,
  which many shapes satisfy, so there is nothing to infer from. Write the types.
- **"A handler cannot have lifetimes in its parameter types."** It cannot
  *borrow* from the request, because extractors are owned. Parameter types that
  carry lifetimes chosen by the library, like Bevy's `Res<'w, T>`, are fine.
- **"Raising the arity cap fixes too-many-arguments errors."** It postpones them.
  Group arguments into struct extractors.

## Summary

- When a function is rejected as a handler, find the reason with narrower
  questions: one assertion per argument (`FromRequestParts` for all but the
  last, `FromRequest` with an inferred marker for the last), plus `Clone`,
  `Send` and the output's `IntoResponse`. A `debug_handler!` macro, or axum's
  `#[debug_handler]`, writes most of those checks for you.
- E0283 on a handler means a type with two applicable impls, typically an
  extractor that implements both extractor traits. Make it one or the other.
- Closures used as handlers need full, owned parameter types: their types are
  not inferred from a `Handler` bound, and extractors cannot be borrowed.
  Lifetimes that the library chooses, as in Bevy's parameters, are fine.
- Handlers must be `Clone` (one clone per request: share data with `Arc`) and
  `'static` (move owned data in, never borrow locals).
- With one candidate impl, the compiler explains a failed bound down to its
  root cause; with one impl per arity it does not choose and says only that the
  bound failed.
- `#[diagnostic::on_unimplemented]` (Rust 1.78) replaces the message and label
  of that error and adds notes; `#[diagnostic::do_not_recommend]` (Rust 1.85)
  stops the compiler from explaining through an impl. Both are hints, and
  neither changes what compiles.
- Use the pattern for open, frequently used entry points whose signatures the
  library can exploit; prefer traits, enums, builders or macros otherwise. Keep
  markers private, treat new impls as potential breaking changes, and prefer few,
  wide extractors.
- On nightly (2026-12-22), `fn_traits` gives overloaded call syntax and
  `specialization` gives bound-based overloading; variadic generics do not exist
  even as an unstable feature.

## Exercises

1. A handler `async fn list_notes(Query(page): Query<Paging>, Method(m): Method)`
   is rejected. Use the assertion helpers to find out why, and read the error.
   Why does this error explain the cause in detail, when the one from `get` did
   not?
   *Hint:* `Query<T>` has a single `FromRequestParts` impl, with a condition on
   `T`.
2. Extend `debug_handler!` so that it also accepts handlers without a return
   type, such as `async fn delete_note(Path(id): Path<u32>, State(s): State<AppState>) { .. }`,
   and use it on that handler.
   *Hint:* add an arm, before the existing one, that matches a body with no
   `-> $ret:ty` and calls the macro again with `-> ()`.
3. In the tiny framework of this chapter, put `#[diagnostic::on_unimplemented]`
   on the `Extract` trait so that the check `assert_extract::<u32>()` reports
   "`u32` is not an extractor". What does the help line under your note say,
   and why?
   *Hint:* the format string can use `{Self}`; look at how many impls of
   `Extract` exist in your test program.
4. Fix `ch18_captured_local_borrow` in two ways: by moving an owned `String`
   into the closure, and by moving an `Arc<str>`. What does each cost per
   request?
   *Hint:* remember that the router clones the handler for every request.
5. A colleague proposes to replace a library's `fn on_event(&mut self, name: &str,
   callback: Box<dyn FnMut(&Event)>)` with an axum-style `fn on<T, H: Handler<T>>`
   that accepts handlers with extractors such as `Payload<T>` and `Timestamp`.
   List two arguments for the change and two against, using this chapter's
   guidelines.
   *Hint:* ask who adds new kinds of argument, how often the entry point is used,
   and what the error messages will look like.
