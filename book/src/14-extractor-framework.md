# A Reusable Extractor Framework

Chapter 7 built a small framework from scratch: a context, an extractor trait,
a handler trait with a tag, one blanket impl per arity, and a registry of
erased handlers. Chapters 8 to 11 found the same five parts inside axum and
Bevy, wrapped in a great deal of other machinery. By now the parts should look
familiar enough to be boring, and boring code is code that a macro should
write.

That is the subject of this chapter. Suppose you are writing a command-line
tool with thirty subcommands, a worker that processes jobs from a queue, or an
application that dispatches events to subscribers. In each case you would like
to register plain functions whose signatures say what they need:

```rust,ignore
cli.command("add", |Arg(a): Arg<i64>, Arg(b): Arg<i64>| a + b);
queue.worker("square", |_: AtMostThreeAttempts, Payload(n): Payload<u64>| n * n);
bus.subscribe("billing", |On(order): On<OrderPlaced>, Seq(seq): Seq| ...);
```

The macro `extractor_framework!` from `overload-lab` generates the mechanism
for any context type, in one invocation. We first read what it generates,
then apply it to four unrelated domains, and finish with the part that is easy
to forget: testing that the wrong handlers are rejected, with diagnostics that
say why.

**In this chapter you will learn:**
- a six-step recipe for a tuple-dispatch framework, and which steps are
  mechanical
- what `extractor_framework!` generates, line by line, and why each line is there
- how to design extractors: ones that consume input in order, ones named by a
  type, guards that carry a policy, and ones that select by run-time type
- why an optional extractor must put back what it consumed
- how output conversions let handlers return whatever is natural for them
- why "is not a handler" diagnostics cannot say which argument is wrong, and two
  helpers that can
- how to keep the negative cases tested

## A recipe

Here is the recipe, distilled from Chapter 7 and from axum and Bevy:

1. **Choose the context**: what extractors read from. A parsed command line, a
   job, an event, a container of services. Extractors get `&mut` access to it,
   so that they can consume parts of it.
2. **Define the extractor trait**: `fn extract(ctx: &mut Ctx) -> Result<Self, Out>`.
   The error type is the framework's *output* type. A failed extraction is not
   an exception to be handled later; it is already the answer, which the
   framework returns without running the handler. This is a simpler form of
   axum's rejections, which must implement `IntoResponse`.
3. **Define the handler trait** with a tag: `Handler<T>: Clone + 'static`.
4. **Write one blanket impl per arity**, from a macro. The tag is the tuple of
   the argument types; a marker such as axum's `M` is needed only when two
   kinds of extractors compete for the same position (Chapter 8).
5. **Erase at registration**: store a `Box<dyn Fn(&mut Ctx) -> Out>`, created
   where the handler's type and tag are still known.
6. **Test the negative cases**: the handlers that must be rejected, and the
   diagnostics they produce.

Steps 2 to 5 are the same for every framework, up to the names of the types.
That is what `extractor_framework!` packages.

## What the macro writes

Before reading the macro, let us read its output. Here is what it generates for
a context `Words`, an output `String`, and the names `FromWords` and
`WordsHandler`, written by hand for two arities, 0 and 2 (the macro writes 0 to
12). The program compiles and runs (`code/examples/ch14_expanded.rs`):

```rust
{{#include ../../code/examples/ch14_expanded.rs:expansion}}
```

Each part is one step of the recipe:

- `FromWords` is the extractor trait of step 2, with `String` as both the
  output and the error.
- `WordsHandler<T>` is the handler trait of step 3. Its `call` takes the
  handler by value, `self`, because the impls are for `FnOnce` closures; the
  `Clone` supertrait makes up for it, since a handler that is called many times
  is cloned before each call. The provided method `into_boxed` is step 5,
  inside the trait: it captures the handler in a closure that clones and calls
  it, and returns that closure as a trait object whose type mentions neither
  the handler nor the tag.
- The two impls are step 4. Their tags are `()` and `(A1, A2)`. Each extracts
  its arguments in order and returns early with the extractor's error, which is
  already a `String`; the result of the call goes through `Into<String>`.

The rest of the file defines a `Next` extractor that takes the next word, boxes
the two handlers with `into_boxed`, and calls them. It prints:

```text
{{#include ../../code/output/ch14_expanded.txt}}
```

The last line comes from calling the two-argument handler on a context with one
word: the first `Next` succeeds, the second fails with "out of words", and that
string is the result. The handler's body never ran.

### The macro itself

Here is `extractor_framework!`, from `code/crates/overload-lab/src/lib.rs`:

```rust
{{#include ../../code/crates/overload-lab/src/lib.rs:framework_macro}}
```

Read it in three parts.

**The invocation syntax.** The matcher accepts four lines of the form
`name = value;`. `context` and `output` are types (`$Ctx:ty`, `$Out:ty`), so
any type works, including a generic one such as `Result<String, String>`.
`extractor` and `handler` are identifiers, because the macro declares traits
with those names. The words `context`, `output` and so on are not Rust: they
are literal tokens that the matcher requires, which makes the invocation
self-describing.

**The two traits.** They are the expansion we just read, with two additions.
The doc comments become the generated traits' documentation. And the handler
trait carries `#[diagnostic::on_unimplemented]` with a message and a note that
fit any framework, since the macro cannot know what the extractors will be.
We will read the resulting diagnostic below.

**The impls.** `__extractor_arities!` is the recursive technique of Chapter 13:
it starts with an empty prefix, `[]`, and the names `A1` to `A12`, emits the
impl for the current prefix, and recurses with one more name in the prefix, so
one invocation produces the impls for arities 0 to 12. Each impl comes from
`__extractor_arity!`, which is the expansion above with `$( .. )*` around the
parts that repeat. The fragments `$Ctx:ty` and `$Out:ty` are passed down through
both helper macros: a captured `ty` fragment can be forwarded to another
macro's `ty` matcher as one opaque piece. The helpers are `#[macro_export]`, so
that the expansion can reach them as `$crate::__extractor_arity!` from any
crate, and `#[doc(hidden)]`, because they are not meant to be called directly.

The impls use `FnOnce` and `Clone`, like axum's (Chapter 8), rather than `Fn`,
like Actix Web's (Chapter 9). `FnOnce` accepts the most closures: a closure
that moves a captured value out when it runs is `FnOnce` but not `Fn`. The
price is the clone before each call.

## Domain 1: a command-line dispatcher

A command-line tool reads a command name and its arguments, and runs the
command. With the framework, a command is a function whose arguments say what
it needs from the command line (`code/examples/ch14_cli.rs`).

The context is the parsed command line, with a cursor over the positional
arguments. The output is a reply, and a few `From` impls let handlers return
whatever is natural for them:

```rust
{{#include ../../code/examples/ch14_cli.rs:context}}
```

This is overloading on the return type (Chapter 3), the same idea as axum's
`IntoResponse`: the framework accepts any result that converts into a `Reply`.
A handler can return an `i64`, a `String`, a `&'static str` or an `Option` of
any of those, and `None` means failure.

The framework is one invocation:

```rust
{{#include ../../code/examples/ch14_cli.rs:framework}}
```

Now the extractors, which are where the design happens:

```rust
{{#include ../../code/examples/ch14_cli.rs:extractors}}
```

- `Arg<T>` takes the *next* positional argument and parses it. Because it moves
  the cursor, two `Arg` extractors in one signature read two different
  arguments, in order. The order of the parameters in a handler's signature is
  the order of the arguments on the command line.
- `Rest` takes all the positional arguments that are left.
- `Opt<K>` reads an option, `--name=value`, whose name, value type and default
  are given by a type that implements `OptKey`. `Opt<Base>` reads `--base` as a
  `u32` and defaults to 10. An extractor parameterized by a type is a way to
  pass configuration to an extractor through the signature, where values
  cannot go.

The dispatcher is step 5 of the recipe: it erases each handler as it is
registered, with `into_boxed`, and keeps the boxes in a map:

```rust
{{#include ../../code/examples/ch14_cli.rs:dispatcher}}
```

`command` is generic over the handler `H` and its tag `T`, which the caller
never writes; after `into_boxed`, neither appears in the map's type. Here are
the handlers, two functions and two closures:

```rust
{{#include ../../code/examples/ch14_cli.rs:handlers}}
```

And the command lines we run:

```rust
{{#include ../../code/examples/ch14_cli.rs:run}}
```

Before you run it, predict three lines. `add 2` has one argument: which
extractor fails, and with which message? `show 5 --base=99`: the extractors
succeed, and `show` returns `None`; what does the user see? And `pong`?

```text
{{#include ../../code/output/ch14_cli.txt}}
```

`add 2` fails in the *second* `Arg`, which reports "missing argument #2": the
first one had already consumed `2`. `show 5 --base=99` returns `None`, which
`From<Option<T>>` turns into a failed reply, "no result". `pong` is not a
registered command, which the dispatcher reports itself. The closure for `echo`
shows that an extractor can appear in any position: `Opt<Verbose>` reads an
option, not a positional argument, so it does not disturb the cursor.

### One call, from registration to reply

It is worth following one command through the whole machinery, because it
crosses the line between what the compiler decides and what happens at run
time.

![What happens once, when a handler is registered, and on every call. Registration infers the tag and erases the handler; a call runs the extractors in order, the handler, and the output conversion.](../images/ch14-call-flow.svg)

When `command("show", show)` is compiled, the compiler must prove
`show: CliHandler<?T>`. The function item's type says it takes two arguments,
so only the arity-2 impl can apply; its `where` clause requires `Arg<u32>` and
`Opt<Base>` to be extractors and `Option<String>` to convert into `Reply`, all
of which hold. The tag is therefore `(Arg<u32>, Opt<Base>)`. `into_boxed` then
wraps the handler in a closure whose type mentions none of this. All of that is
settled once, before the program runs.

When `run("show 255 --base=16")` executes, nothing is left to decide. The line
is parsed into a context, the map finds the boxed closure, and the closure
clones `show` (a zero-sized function item, so the clone is free) and calls the
arity-2 impl's `call`. That method was compiled for this one tag: it calls
`Arg::<u32>::extract`, which reads `255` and moves the cursor, then
`Opt::<Base>::extract`, which finds `--base=16`, then `show` itself, and finally
converts `Some("ff")` into a successful reply. There is no search for an impl
and no type check at run time: only a hash map lookup and an indirect call
through the box, and then code that is as direct as if you had written it by
hand.

Extracting in order, with each extractor able to change the context for the
next one and to stop the whole call, is a design choice with consequences.
Chapter 17 compares it with frameworks that extract all arguments
independently.

## Optional extractors, and putting things back

Commands often have optional arguments: `repeat [COUNT] WORD` repeats a word,
three times for `repeat 3 hey` and once for `repeat hey`. An optional extractor
seems easy to write: try the extractor, and turn a failure into `None`. Here is
that first attempt, as a wrapper (`code/examples/ch14_optional_args.rs`, which
has a smaller command-line context with an `Arg<T>` like the one above):

```rust
{{#include ../../code/examples/ch14_optional_args.rs:naive}}
```

And here is a second version, written as an impl of the extractor trait for
`Option<E>`, so that a handler can simply take an `Option`:

```rust
{{#include ../../code/examples/ch14_optional_args.rs:optional}}
```

The two handlers differ only in which version they use:

```rust
{{#include ../../code/examples/ch14_optional_args.rs:handlers}}
```

Before you run it: for the command line `hey`, without a count, the optional
count fails to parse `hey` as a number and becomes `None`. What does the naive
version print?

```text
{{#include ../../code/output/ch14_optional_args.txt}}
```

The naive version fails with "missing argument #2". `Arg<usize>` moved the
cursor past `hey` *before* it tried to parse it, and the failed parse did not
move it back, so the next `Arg` found no argument left. An extractor that
consumes the context has an effect even when it fails, and turning its failure
into `None` hides the failure but not the effect. The second version saves the
cursor before trying and restores it on failure: a small case of
*backtracking*. Our context's whole state is one index, so saving it is cheap;
a context with more state would need to be cloned, or to keep an undo log.

Two more details. The impl `impl<E: FromCli> FromCli for Option<E>` is allowed
although `Option` comes from the standard library, because `FromCli` belongs to
our crate (the macro declared it here). And this `Option<E>` turns *every*
failure into `None`, including a count that is present but malformed, such as
`repeat 3x hey`. axum 0.8 draws that line more carefully: `Option<T>` is an
extractor only for types that implement `OptionalFromRequestParts` (or
`OptionalFromRequest`, for extractors that read the body), which decide what
"absent" means, and a malformed value is still rejected (Chapter 8).
Chapter 17 comes back to extraction as a sequence of effects on a shared
context, which is what makes optional and alternative extraction subtle.

## Domain 2: a job queue with guards

A job queue hands jobs to workers and decides what to do with the result: done,
retry later, or give up (`code/examples/ch14_jobs.rs`).

```rust
{{#include ../../code/examples/ch14_jobs.rs:context}}
```

The conversion from `Result` encodes a policy: an `Err` returned by a worker
means "try again", because a worker that fails probably met a temporary
problem. Some failures are not temporary, and the extractors know which:

```rust
{{#include ../../code/examples/ch14_jobs.rs:extractors}}
```

`Payload<T>` parses the payload, and a payload that does not parse never will,
so its failure is `Fatal`. `Attempt` reports the attempt number and never
fails. The last two are *guards*: zero-sized types that carry no data and exist
only to stop a worker before it runs. `AtMostThreeAttempts` gives up on a job
after its third attempt; `BeforeDeadline` refuses a job whose deadline has
passed. A guard turns a policy into a type, and a worker opts into the policy
by naming the type in its signature:

```rust
{{#include ../../code/examples/ch14_jobs.rs:handlers}}
```

Read the signature of `square` aloud: "a worker that runs at most three times,
needs the attempt number, and needs a payload that parses as a `u64`". The
guard comes first, so that it is checked before anything else; the extractors
run in the order of the parameters.

The queue registers the workers by name, erased, and processes a list of jobs,
putting the jobs that asked for a retry back at the end with one more attempt:

```rust
{{#include ../../code/examples/ch14_jobs.rs:queue}}
```

Before you run it: the job `square 12` fails on its first two attempts, by
design. On which line of the output does it finally succeed? And what happens to
`busy`, which always fails?

```text
{{#include ../../code/output/ch14_jobs.txt}}
```

`square 12` is retried twice and succeeds on attempt 3, at time 7. `square x`
never reaches the worker's body: its payload does not parse, a fatal failure.
`busy` is retried until its fourth attempt, where the guard stops it before the
worker runs, with "giving up after 3 attempts". The two `greet` jobs show the
deadline guard both ways: Ada's job runs at time 3, before its deadline of 5;
Bob's job, with a deadline of 2, is refused at time 4.

In axum, guards are extractors too: an extractor that checks an API key and
rejects the request with `401` makes a handler that takes it an authenticated
handler (Chapter 8 writes one). Policies that apply to many handlers at once
are usually middleware instead; a guard extractor is the right tool when the
policy belongs to one handler and should be visible in its signature.

## Domain 3: an event bus

An event bus delivers events of many types to subscribers. With the framework,
a subscriber's signature says which events it wants (`code/examples/ch14_event_bus.rs`):

```rust
{{#include ../../code/examples/ch14_event_bus.rs:context}}
```

The context is one delivery: the event, as a `Box<dyn Any>` because its type
varies, and a sequence number. The output says whether the subscriber ran. The
extractors:

```rust
{{#include ../../code/examples/ch14_event_bus.rs:extractors}}
```

`On<E>` succeeds only when the event is an `E`: `downcast_ref` returns `None`
for any other type, and the extractor turns that into `Handled::NotForMe`. So a
subscriber that takes `On<UserJoined>` runs for `UserJoined` events and is
skipped for all others, and a subscriber that takes no `On` at all runs for
every event. The bus numbers each event, delivers it to every subscriber, and
prints the ones that ran:

```rust
{{#include ../../code/examples/ch14_event_bus.rs:bus}}
```

```rust
{{#include ../../code/examples/ch14_event_bus.rs:subscribers}}
```

```text
{{#include ../../code/output/ch14_event_bus.txt}}
```

The third event is a `&'static str`, which no subscriber asks for except the
auditor, which asks for nothing in particular.

This design selects subscribers *at run time*, by trying them all; the
extraction failure is the filter. A bus could instead select *statically*: keep
one list of subscribers per event type, keyed by `TypeId`, and call only that
list. That is faster when there are many subscribers, but it requires knowing,
at registration, which event a subscriber is for, which means the subscriber
can depend on only one event type. The extractor design keeps subscribers free
to combine `On<E>` with any other extractor; Exercise 2 shows its limit.

## Domain 4: dependency injection

The last domain inverts the usual direction. Instead of a framework calling
handlers with parts of a request, a *container* of services calls functions
with the services they ask for (`code/examples/ch14_di_container.rs`):

```rust
{{#include ../../code/examples/ch14_di_container.rs:container}}
```

The container stores at most one service per type, keyed by `TypeId`, and
`Inject<T>` hands out a clone of the service of type `T`, or fails with a
message naming the missing type. `call` runs any function whose arguments the
container can supply. Note the output type: `Result<String, String>`, a generic
type, which `$Out:ty` accepts like any other. The handlers below return a
`Result` themselves: an impl of `From<String>` for the standard library's
`Result` would be an orphan (Chapter 6), so there is no conversion from a bare
`String`.

```rust
{{#include ../../code/examples/ch14_di_container.rs:services}}
```

```text
{{#include ../../code/output/ch14_di_container.txt}}
```

`uptime` fails the first time, because no `Clock` has been provided yet, and
succeeds after `provide(Clock(42))`. A service that is expensive to clone, or
must be shared, is provided as an `Arc`, as `Templates` is: cloning the `Arc`
clones a pointer. Bevy's resources are this idea grown up: `Res<T>` is an
injected service, borrowed instead of cloned, and the access sets of Chapter 10
record which systems borrow what. Exercise 3 removes the `Clone` requirement.

A missing service is a run-time error here, because the type of the container does
not say what is in it. Chapter 20 builds a container whose type does.

## Design questions

The macro takes care of the mechanism; the design of a framework is in the
answers to a few questions, which the four domains answered in different ways.

**What is the context?** Whatever the extractors need, and nothing more. It is
passed as `&mut`, so extractors can consume it (the cursor of the command line)
or record things in it (the fixtures of Exercise 4). If extractors need shared
services, the context can hold `Arc`s or references; the dependency-injection
container is a context made only of services.

**What is the output?** One type that every failure and every result converts
into. An enum fits when the framework acts on the result, as the job queue acts
on `Done`, `Retry` and `Fatal`. A `Result` fits when the result is only
reported. In both cases, `From` impls into the output keep extractors and
handlers short.

**Who decides what a failure means?** The extractor that fails, because only it
knows whether the failure is permanent. In the job queue, a payload that does
not parse is `Fatal`, while the worker's own `Err` means `Retry`. A framework
whose extractors all fail with the same generic error throws that knowledge
away.

**Extractor or parameter?** A value that many handlers need, or a policy, is an
extractor (`Arg<T>`, `AtMostThreeAttempts`). A value that one handler needs and
nobody else cares about can be a field of a type that one extractor parses.
When a handler needs more than a handful of extractors, a struct that groups
them, with its own extractor impl that calls theirs, keeps signatures readable
and stays well below the arity cap.

**Run-time or compile-time selection?** The event bus selects subscribers at
run time, by letting extraction fail; a registry keyed by type selects them
before calling anything. The first is more flexible, the second faster and
easier to analyze. Bevy's scheduler, which must know before running a system
what it will touch, is firmly on the static side (Chapters 10 and 11).

## Testing the negative cases

A framework is also defined by what it rejects. Here is a handler with one
argument that is not an extractor (`code/compile_fail/ch14_not_an_extractor.rs`,
which defines a context `Ctx`, an extractor `N` and a function
`run<T, H: CtxHandler<T>>`):

```rust
{{#include ../../code/compile_fail/ch14_not_an_extractor.rs:caller}}
```

```text
{{#include ../../code/compile_fail/ch14_not_an_extractor.stderr}}
```

The message is the one the macro wrote with `on_unimplemented`: the function
item `fn(N, u32) -> String {scaled}` "is not a handler for this framework". The
label shows the bound that failed, `CtxHandler<_>`, and the `_` is telling: the
tag was never inferred, because no impl applied, so there is no tag to show.
The note is the macro's generic explanation, and the last note shows where the
requirement comes from, the bound on `run`.

Now a handler whose arguments are fine but whose result is not a `String`
(`code/compile_fail/ch14_wrong_output.rs`):

```rust
{{#include ../../code/compile_fail/ch14_wrong_output.rs:caller}}
```

```text
{{#include ../../code/compile_fail/ch14_wrong_output.stderr}}
```

The same message. From the compiler's point of view, both handlers failed the
same way: it looked for an impl of `CtxHandler<_>`, found the one for their
arity, and could not satisfy its `where` clause. Which of the clauses failed,
`u32: FromCtx` or `i64: Into<String>`, is a detail the diagnostic does not
report. With twelve arguments, "one of them is wrong" is not much help.

### Asking one question at a time

The fix is to ask the compiler smaller questions, each of which can only fail
for one reason (`code/examples/ch14_assert_extractor.rs`):

```rust
{{#include ../../code/examples/ch14_assert_extractor.rs:helpers}}
```

`assert_extractor::<E>()` compiles only if `E` is an extractor. It does nothing
at run time; its whole job is its bound. `assert_handler(&h)` compiles only if
`h` is a handler, and returns the name of the tag that the compiler inferred,
which is a handy way to see the tag:

```rust
{{#include ../../code/examples/ch14_assert_extractor.rs:checks}}
```

```text
{{#include ../../code/output/ch14_assert_extractor.txt}}
```

Asked about the bad argument directly, the compiler names it
(`code/compile_fail/ch14_assert_pinpoints.rs`):

```rust
{{#include ../../code/compile_fail/ch14_assert_pinpoints.rs:checks}}
```

```text
{{#include ../../code/compile_fail/ch14_assert_pinpoints.stderr}}
```

"the trait bound `u32: FromCtx` is not satisfied", and a `help` listing the
types that are extractors. That is the diagnostic we wanted from the start.
axum offers the same idea as an attribute, `#[debug_handler]`, from the
`axum-macros` crate (re-exported by axum 0.8.9 with its `macros` feature). In
axum-macros 0.5.1, `src/debug_handler.rs` generates one check per argument, plus
checks of the result type, of the order of the arguments and of whether the
future is `Send`. Chapter 18 writes a declarative version for mini-axum.
Exercise 5 writes the companion check for the result type.

### Keeping the negatives tested

Diagnostics are part of a framework's interface: users read them more often
than its documentation. This book keeps its negative cases in
`code/compile_fail/`, each with the diagnostic it must produce, and checks them
on every change (Appendix A). A library can do the same with a "UI test"
harness that compiles small programs and compares their errors with stored
snapshots; the `trybuild` crate is a widely used one. Without such tests, a
change to a bound can silently turn a precise error into a vague one, or an
error into an accepted program.

## Other domains

The four domains above are implemented; here are more contexts where the same
recipe fits. They are design suggestions, not tested code (except the test
fixtures, which Exercise 4 implements).

| Domain | Context | Extractors | Note |
|---|---|---|---|
| test fixtures | a test's environment | `TempDir`, `Database`, ... | each fixture built per test, possibly from other fixtures |
| GUI callbacks | the widget that fired and the app state | `Widget`, `Theme`, `Clicked` | erased to `Box<dyn FnMut>` per widget |
| actor messages | a mailbox entry | `Msg<M>`, `Sender`, `Ctx` | like the event bus, selected by message type |
| request validation | a form | `Field<K>`, `Required<K>` | extractors named by type, like `Opt<K>` |
| plugins or scripting hooks | a host API | `Config`, `Logger`, `Args` | the host calls functions the plugin registered |

## From here to a crate

`overload-lab` is made for this book. Part VII starts from it and asks what
changes when strangers are to use it: the macro becomes a set of generic traits, the
diagnostic names the wrong argument, and the result, `tupled`, works without `std`.

## Common confusions

- **"The extractor needs its own error type."** In this design the error *is*
  the output: a failed extraction is the framework's answer. Give the output
  type `From` impls instead, so that extractors and handlers can produce it
  easily.
- **"The extractors run in any order."** They run left to right, in the order of
  the parameters, and each can change the context for the next (the cursor of
  `Arg`) or stop the call (a guard). Put guards first.
- **"A handler must be a `fn` item."** Closures are handlers too, as long as
  they are `Clone + 'static`: a closure that captures a non-`Clone` value is not
  `Clone` (Chapter 18 shows the error, and `Arc` as the fix).
- **"`into_boxed` loses the handler."** The boxed closure owns the handler and
  clones it before each call, because each call consumes a copy (`FnOnce`).
- **"Twelve arguments is a hard limit."** It is the limit of this macro, which
  could generate more impls (Chapter 13). Chapter 15 goes past it, trading the
  library's limit for the compiler's recursion limit; a handler with that many
  arguments is better served by an extractor that groups them.
- **"The diagnostic will point at the bad argument."** It reports the handler as
  a whole. Check arguments one at a time with `assert_extractor`.

## Summary

- A tuple-dispatch framework is six steps: context, extractor trait, handler
  trait with a tag, per-arity impls, erasure, negative tests. Steps 2 to 5 are
  mechanical, and `extractor_framework!` writes them for any context and output.
- The macro's impls extract arguments left to right, return the first failure
  as the result, and convert the handler's result with `Into<Out>`. `into_boxed`
  erases the handler and its tag.
- Extractors are where design happens: consuming extractors make order
  meaningful, type-parameterized extractors carry configuration, guards turn
  policies into types, and failing extractors can select handlers at run time.
- An extractor that fails may already have changed the context; an optional
  extractor must restore it, or the next extractor sees the wrong input.
- Output conversions (`From` impls into the output) let handlers return
  whatever is natural, as axum's `IntoResponse` does.
- "Is not a handler" diagnostics cannot say which part failed; helpers with a
  single bound, such as `assert_extractor`, can.
- Keep the rejected programs and their diagnostics under test.

## Exercises

1. Add an extractor `Need<K>` to the command-line dispatcher: like `Opt<K>`, but
   the option is required, and a missing option fails with
   `error: --port is required`.

   *Hint:* `OptKey` without the default is enough; use `ok_or_else` on the
   lookup.

2. Write an event-bus subscriber that takes `On<Joined>` and `On<Left>`, and
   predict when it runs. Then change the events so that one subscriber can
   handle "joined or left".

   *Hint:* one delivery carries one event. A single event type can have
   variants.

3. `Inject<T>` requires `T: Clone`. Change the container so that it stores
   services behind `Arc` and hands out an `Arc<T>`, so that any
   `Send + Sync + 'static` service can be injected, including one that holds a
   `Mutex`.

   *Hint:* store `Arc<dyn Any + Send + Sync>`; `Arc` has a `downcast` method for
   exactly that type.

4. Implement the test-fixture domain from the table: a `TestCtx` that records
   which fixtures were built, a `Verdict = Result<(), String>` output,
   fixtures `TempDir` and `Database` (which builds its own `TempDir`), and a
   `run_test` function.

   *Hint:* inside one extractor you can call another extractor's `extract`.

5. Write a helper that checks only the result type of a one-argument handler,
   so that `fn double(N(n): N) -> i64` is reported as "`String: From<i64>` is
   not satisfied" rather than "not a handler".

   *Hint:* a generic function with the bounds `F: FnOnce(A) -> R` and
   `R: Into<String>`, called with `&double`.
