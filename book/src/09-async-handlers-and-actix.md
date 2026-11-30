# Async Handlers, and Actix Web's Variant

Every handler in Chapter 8 was an `async fn`, and we never stopped to ask why.
A synchronous function would have been simpler to explain: the router calls it,
it returns a response, done. But real web frameworks spend most of their time
waiting (for a socket, a database, another service), and in Rust waiting
without blocking a thread means futures. So `axum::Handler` does not return a
response. It returns a *future* of a response, and that one change touches every
part of the pattern: the trait needs to name a type that has no name, every
value involved must be safe to move between threads, the extractors become
async too, and an innocent-looking handler can stop being a handler with an
error message that does not say why.

Here is that last puzzle, to keep in mind for the whole chapter. This handler
uses a reference-counted pointer, does some other async work, and returns a
string. It looks harmless. It is rejected, and the error does not mention the
`Rc` at all. By the end of the first half of the chapter you will know why, and
how to make the compiler tell you.

```rust
{{#include ../../code/compile_fail/ch09_rc_across_await.rs:handler}}
```

The second half looks at a different design. Actix Web accepts the same kind of
handlers as axum, through the same pattern, but it made other choices: its tag
is just the tuple of argument types, a tuple of extractors is itself an
extractor, the body is a run-time resource instead of a type rule, and nothing
has to be `Send`. Building a miniature of it, and running both side by side,
shows that these are real trade-offs and not accidents.

**In this chapter you will learn:**
- why every `async fn` returns a different type, and how a handler trait names
  the future it returns (and why mini-axum, like axum, boxes it)
- what `block_on` does when it runs a future, and what a real executor adds
- why every handler, extractor and future must be `Send`, how to find the value
  that breaks it, and two ways to fix it
- how async extractors are declared, and why the trait says
  `-> impl Future + Send` instead of `async fn`
- which handler shapes work: `async fn`, closures returning async blocks, and
  async closures (stable since Rust 1.85)
- how Actix Web 4.17.0 implements the same pattern with a different tag, and
  what that changes for the body and for `Send`
- the difference between extracting arguments one after the other and all
  together, observed in a program

## Every `async fn` has its own future type

Start with two ordinary async functions, the kind you would register as
handlers (`code/examples/ch09_handler_future.rs`):

```rust
{{#include ../../code/examples/ch09_handler_future.rs:two_fns}}
```

An `async fn` does not run when you call it. Calling it builds a value that
*can* run later: a future. `hello()` has the type
`impl Future<Output = &'static str>`, and `word_count(..)` has the type
`impl Future<Output = String>`. Those `impl Future` types are not just
placeholders for "some future": each one is a concrete type that the compiler
generated for that function, a state machine that stores the function's
arguments and its local variables, plus a note of where it last stopped. You
cannot write its name, but you can ask for it. The helper below is generic over
any future and prints the type it was instantiated with:

```rust
{{#include ../../code/examples/ch09_handler_future.rs:helpers}}
```

Before you run it, predict: will the two futures have the same type? They have
different outputs, so surely not; but what will their names look like?

```rust
{{#include ../../code/examples/ch09_handler_future.rs:anonymous}}
```

```text
{{#include ../../code/output/ch09_handler_future.txt:1:2}}
```

Two different types, each named after its function. The `{{closure}}` part says
that rustc builds the body of an async function much like a closure; the exact
spelling is whatever `std::any::type_name` prints with this compiler, and Rust
does not promise to keep it. What matters is the fact behind it: **every async
function returns its own, unnameable future type.** Two async functions with
identical signatures still return different types, exactly as two functions
with identical signatures have different function item types (Chapter 5).

You have already seen these types in diagnostics without being told: when
rustc printed `fn(u32) -> impl Future<Output = String> {show}` in Chapter 8,
the `impl Future<Output = String>` was the future type of `show`.

For the tuple-dispatch pattern, this is one more type the compiler must read
off a handler's signature. The bound on mini-axum's handler impls says
`F: FnOnce(T1, .., Tn) -> Fut` and `Fut: Future<Output = Res> + Send`. `Fut`
is a type parameter of the impl, like the argument types, and inference fills
it in from the function, like the argument types. The thread of Chapter 5,
"the compiler can see a function's parameter types", extends to its return
type: the compiler sees the future, and through `Future<Output = Res>` it sees
what the future will produce.

## Naming the handler's future

Now look at the trait those functions must implement. Here is mini-axum's
`Handler` again, as Chapter 8 introduced it:

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:handler_trait}}
```

`call` returns `Self::Future`, an associated type. That is how a trait method
returns "some future, chosen by each implementation": every impl sets
`type Future = ...` to its own type. For a single function that would be easy:
the impl could say `type Future = Fut`, the future type of the function. But the
handler's `call` must do more than call the function. It must extract every
argument first (and extraction is async too, as we will see), return early with
a rejection if one fails, and finally turn the function's output into a
`Response`. That whole sequence is one more async block, written inside the
impl, and the future of an `async` block has no name either.

The obvious idea is to write `impl Future` as the associated type. Here is a
minimal trait with the same shape, and an impl that tries it
(`code/compile_fail/ch09_impl_trait_in_assoc_type.rs`):

```rust
{{#include ../../code/compile_fail/ch09_impl_trait_in_assoc_type.rs:impl}}
```

The compiler rejects it:

```text
{{#include ../../code/compile_fail/ch09_impl_trait_in_assoc_type.stderr}}
```

The error code is E0658, which means "this feature exists but is unstable". The
caret points at the `impl Future<Output = String>` in the associated type: on
stable Rust, `impl Trait` may appear in argument position, in the return type of
a function, and (since Rust 1.75) in the return type of a trait method, but not
as the value of an associated type. The note links to the tracking issue, where
the feature has been under discussion for years.

So the impl must name a type it can write. The standard answer is to *erase*
the future: put it in a box and refer to it through a trait object. Here is the
impl for handlers with no arguments, the shortest one:

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:arity_zero}}
```

Read the associated type from the inside out:

- `dyn Future<Output = Response>` is "some future that produces a `Response`":
  a trait object, whose concrete type is forgotten.
- `+ Send` keeps one fact about the forgotten type: it may be sent to another
  thread. Without it, the trait object would not be `Send` even if the future
  inside were, because a trait object only has the auto traits it lists.
- `Box<..>` puts it on the heap, because a trait object has no size known at
  compile time.
- `Pin<..>` promises that the future will not move again. A future may hold
  references into itself (a local variable borrowed across an `.await` lives
  inside the same state machine), so once polled it must stay where it is.
  `Box::pin` allocates and pins in one step.

The body, `Box::pin(async move { self().await.into_response() })`, is the async
block we could not name: call the function, await its future, convert its
output. The per-arity impls (Chapter 8) build a longer async block with the
same type: extract each argument, await each extraction, call, await, convert.
The cost is one heap allocation per request. axum pays the same: in axum 0.8.9,
`src/handler/mod.rs`, every function impl declares
`type Future = Pin<Box<dyn Future<Output = Response> + Send>>`.

One family of handlers does not need the box. A value that is already a
response (Chapter 8's `get("pong")`) has a future whose type *can* be named:

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:value_handler}}
```

`std::future::Ready<T>` is a future that is ready the first time it is polled,
with a value you give it up front. Since `ready(..)` is an ordinary function
with an ordinary return type, the impl can name it, and no allocation is
needed.

The second helper of the example asks the compiler which `Future` type each
handler gets. It is generic over the tag `T`, which inference finds by unique
candidate, as always:

```rust
{{#include ../../code/examples/ch09_handler_future.rs:boxed}}
```

```text
{{#include ../../code/output/ch09_handler_future.txt:3:5}}
```

The two functions, whose own futures had different types, now produce the
same type: the boxed trait object. The string `"pong"` produces `Ready`. Once
every handler's `call` returns a type that the router can store, the router can
hold all of them in one collection, which is the whole point.

You can also call a handler by hand, without a router. `Handler::call` takes the
handler, a request and a state, and returns the future; `block_on` runs it:

```rust
{{#include ../../code/examples/ch09_handler_future.rs:call}}
```

```text
{{#include ../../code/output/ch09_handler_future.txt:6}}
```

`word_count` took a `String`, so the impl for one argument extracted the body,
called the function and converted the `String` into a `200` response. Which
leaves one thing to explain: what `block_on` did.

## What `block_on` does

A future is a state machine with one method:
`fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>`.
Polling runs the machine until it either finishes, returning
`Poll::Ready(output)`, or cannot continue, returning `Poll::Pending`. A future
that returns `Pending` promises to arrange for the *waker* in the context to be
called when it can make progress; the executor then polls it again.

To see this happen, here is a future that is not ready the first few times it
is polled, standing in for a read from a socket that has no data yet
(`code/examples/ch09_block_on.rs`):

```rust
{{#include ../../code/examples/ch09_block_on.rs:not_yet}}
```

And here is the simplest executor that can run it: poll, and if the answer is
`Pending`, poll again. It counts the polls, so that we can see them:

```rust
{{#include ../../code/examples/ch09_block_on.rs:block_on}}
```

`Waker::noop()` (stable since Rust 1.85) is a waker that does nothing when
called. That is enough here because this executor polls again right away
anyway. A handler that awaits `NotYet` twice before finishing:

```rust
{{#include ../../code/examples/ch09_block_on.rs:handler}}
```

Before running it, predict three things: how many polls `async { 40 + 2 }`
needs, how many `handler()` needs, and when the line "the handler's body
starts" is printed relative to "created the future".

```rust
{{#include ../../code/examples/ch09_block_on.rs:main}}
```

```text
{{#include ../../code/output/ch09_block_on.txt}}
```

The async block finishes on the first poll. The handler needs three: two that
end at the `.await` on `NotYet` (which returns `Pending` twice) and a third that
finishes. And the order of the last lines shows that futures are *lazy*:
calling `handler()` printed nothing; the body started only when `block_on`
polled the future for the first time.

mini-axum's own `block_on`, in `code/crates/mini-axum/src/rt.rs`, is the same
loop:

```rust
{{#include ../../code/crates/mini-axum/src/rt.rs:block_on}}
```

A real executor such as Tokio does much more with the same protocol. It does
not spin: when every task is `Pending` it puts the thread to sleep, and the
wakers registered by sockets and timers wake it up. It runs thousands of tasks
at once, polling whichever ones were woken. And in its default configuration it
runs them on a pool of threads, where an idle thread can *steal* a task from a
busy one. That last point is the reason for the next section.

## Why everything must be `Send`

A task that stops at an `.await` returns `Pending` from `poll`, and its state
machine sits in the executor's queue. The next poll may happen on any thread of
the pool. So between two polls, the future, with every local variable stored
inside it, may move from one thread to another. Rust allows that only for types
that implement `Send`. That is why axum requires it everywhere: in axum 0.8.9,
`Handler<T, S>: Clone + Send + Sync + Sized + 'static`, its
`type Future: Future<Output = Response> + Send + 'static`, and the per-arity
impls require `Fut: Send` for the function's future and `Send` for every
extractor. mini-axum copies those bounds.

`Rc` is the classic type that is not `Send`: its reference count is updated
without synchronization, so two threads holding clones could corrupt it. Now
the opening puzzle makes sense, in principle. Here it is again with the code
that registers it (`code/compile_fail/ch09_rc_across_await.rs`):

```rust
{{#include ../../code/compile_fail/ch09_rc_across_await.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch09_rc_across_await.stderr}}
```

Read it label by label. The first line says that the function item
`fn() -> impl Future<Output = String> {visits}` does not implement
`Handler<_, _>`: the underscores are the tag and the state, which the compiler
could not determine because no impl applied. The caret points at `visits`, the
argument of `get`, and the second label says that the requirement comes from a
bound of `get`. The `note` is the `on_unimplemented` text that mini-axum
attaches to `Handler`; it lists everything that could be wrong, and the right
answer is not even in the list, since the function *is* async. The last note
shows the bound itself, `H: Handler<T, S>`, in mini-axum's `routing.rs`.

Nothing mentions `Rc` or `Send`. Two things conspire to hide them. There are
eighteen candidate impls of `Handler` (one per arity, one for values), and when
several impls could have applied, the compiler does not pick one to explain
what failed inside it. And each of those impls carries
`#[diagnostic::do_not_recommend]`, as axum's do, which tells the compiler not to
explain a failure through that impl at all. Chapter 18 shows both effects in
isolation. Here, the practical lesson is: when a handler is rejected and the
reason is not obvious, ask the compiler a narrower question.

The narrower question is "is this future `Send`?". A function that accepts only
`Send` futures asks exactly that
(`code/compile_fail/ch09_future_not_send.rs`):

```rust
{{#include ../../code/compile_fail/ch09_future_not_send.rs:check}}
```

```text
{{#include ../../code/compile_fail/ch09_future_not_send.stderr}}
```

This diagnostic is one of the best rustc produces; read it all:

- "future cannot be sent between threads safely", with the caret under
  `visits()`, labeled "future returned by `visits` is not `Send`". (This form of
  the error has no code: it is a specialized wording of E0277.)
- The `help` line looks *inside* the future: "within
  `impl Future<Output = String>`, the trait `Send` is not implemented for
  `Rc<i32>`". The future is not `Send` because something it contains is not.
- The first `note` says why the `Rc` is inside: "future is not `Send` as this
  value is used across an await". Its labels point at the two lines that
  matter: `counter` "has type `Rc<i32>` which is not `Send`", and the `.await`
  "occurs here, with `counter` maybe used later".
- The last note points at the `Send` bound in `require_send`, the requirement
  we asked for.

The first note is the heart of it. A local variable that is still alive at an
`.await` must be stored in the state machine, because the function will need it
when it resumes; and whatever the state machine stores decides whether it is
`Send`. For a value with a destructor, such as an `Rc`, "alive" means *in
scope*: `counter` is used after the `.await`, but even if it were not, it would
be dropped only at the end of its scope, after the `.await`, and it would still
be stored. The words "maybe used later" cover that case too: the drop at the
end of the scope is a use.

That suggests the two fixes (`code/examples/ch09_send_fix.rs`). End the `Rc`'s
scope before the `.await`, so that only the `String` built from it crosses the
suspension point:

```rust
{{#include ../../code/examples/ch09_send_fix.rs:scoped}}
```

Or use the thread-safe reference counter, `Arc`, which is `Send` when its
contents are:

```rust
{{#include ../../code/examples/ch09_send_fix.rs:arc}}
```

Both are handlers again:

```text
{{#include ../../code/output/ch09_send_fix.txt}}
```

The same reasoning applies to every type that is not `Send`: a `RefCell` borrow
guard, a `MutexGuard` from `std::sync` (Exercise 2 asks you to predict that
one), a raw pointer. The fix is always the same: do not hold it across an
`.await`.

> [!TIP]
> Keep a three-line `require_send` helper in your project, or use axum's
> `#[debug_handler]` (from the axum-macros crate, enabled by axum's `macros`
> feature). In axum-macros 0.5.1, `src/debug_handler.rs`, one of its checks
> generates exactly this: a function `check<T>(_: T) where T: Future + Send`,
> called with the handler's future.

## Async extractors

Extraction is async in axum too: an extractor may need to read the body as it
arrives, or ask a database whether a session token is valid. Here are
mini-axum's two extractor traits:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:traits}}
```

The methods are not declared `async fn`. They are ordinary functions that
return `impl Future<Output = Result<Self, Self::Rejection>> + Send`. This is
"return-position `impl Trait` in traits", stable since Rust 1.75, the same
release that made `async fn` in traits stable. axum-core 0.5.6 declares both
traits exactly this way, in `src/extract/mod.rs`.

Implementations, on the other hand, may use `async fn`. Here is the `Method`
extractor:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:method}}
```

An `async fn` in an impl is allowed to satisfy a trait method that returns
`impl Future + Send`, as long as its future really is `Send`; the compiler
checks that for each impl. So why not write `async fn` in the trait as well, and
save everyone the long signature? Because then the trait would promise nothing
about `Send`, and generic code could not rely on it. Here is the experiment, with
a trait that uses `async fn` and a generic function that needs a `Send` future
(`code/compile_fail/ch09_async_fn_in_trait.rs`):

```rust
{{#include ../../code/compile_fail/ch09_async_fn_in_trait.rs:trait}}
```

```rust
{{#include ../../code/compile_fail/ch09_async_fn_in_trait.rs:caller}}
```

Will `caller` compile? Every implementation you can imagine might well be
`Send`. But `caller` is generic over `E`, so it is checked against the trait
and nothing else:

```text
{{#include ../../code/compile_fail/ch09_async_fn_in_trait.stderr}}
```

The type in the message, `impl Future<Output = Option<E>>`, is "the future of
`E::extract`, whatever `E` is". The trait says nothing about whether it is
`Send`, so the compiler cannot assume it is. The `help` at the end is precise:
"`Send` can be made part of the associated future's guarantees for all
implementations of `Extract::extract`", followed by the rewritten signature,
`fn extract(..) -> impl std::future::Future<Output = Option<Self>> + Send`.
That is exactly the form axum-core and mini-axum use.

The compiler even warns about the problem before anyone writes a generic
caller. The lint `async_fn_in_trait` fires on `async fn` in a public trait; here
it is turned into an error so that its text can be shown
(`code/compile_fail/ch09_async_fn_in_trait_lint.rs`):

```text
{{#include ../../code/compile_fail/ch09_async_fn_in_trait_lint.stderr}}
```

"Auto trait bounds cannot be specified" is the core of it: with `async fn`, the
trait has no place to write `+ Send`. The note says when the warning does not
matter (a trait used only in your own code, or futures you never need to send),
and the help gives the same rewrite, with a warning of its own: once a public
trait promises `Send`, removing the promise is a breaking change.

> [!NOTE]
> axum 0.7 (axum-core 0.4.5) declared its extractor traits with `async fn` under
> the `#[async_trait]` attribute from the async-trait crate, which rewrites every
> `async fn` into a function returning a boxed future (its documentation says
> `Pin<Box<dyn Future + Send + 'async_trait>>`). axum 0.8 replaced it with the native form
> shown above, so extractors no longer allocate a box each.

## Which functions are handlers

The handler impls want a function that returns a future. A plain function that
returns a response directly is not one
(`code/compile_fail/ch09_sync_fn_handler.rs`):

```rust
{{#include ../../code/compile_fail/ch09_sync_fn_handler.rs:handler}}
```

```text
{{#include ../../code/compile_fail/ch09_sync_fn_handler.stderr}}
```

The shape of the message is the same as for `visits`, and for the same reasons.
This time the note does contain the answer: "the function must be `async`".
`fn() -> &'static str` implements `FnOnce() -> &'static str`, and the
arity-zero impl needs `FnOnce() -> Fut` with `Fut: Future`; `&'static str` is
not a future. The value-handler impl, which would accept a string, does not
apply either: `hello` is a function item, not a string, and function items do
not implement `IntoResponse`.

Closures work as long as they return a future, and there are two ways to write
one (`code/examples/ch09_async_closure.rs`):

```rust
{{#include ../../code/examples/ch09_async_closure.rs:closures}}
```

```text
{{#include ../../code/output/ch09_async_closure.txt}}
```

The first form is an ordinary closure whose body is an `async move` block: it
returns a future, which captures what the block uses. The second and third are
*async closures*, stable since Rust 1.85 (the release notes list "Stabilize
async closures", and the standard library's `AsyncFn`, `AsyncFnMut` and
`AsyncFnOnce` traits carry `#[stable(feature = "async_closure", since =
"1.85.0")]`). The program shows that an async closure satisfies the handler
bound `FnOnce(Path<u32>) -> Fut + Clone + Send + Sync + 'static`: it can be
called like a closure that returns a future, and the third one, which moves a
`String` into itself, is `Clone` because a `String` is. In all three, the
argument type is written out in full, as in `Path(id): Path<u32>`. Chapter 18
shows what happens when it is not.

## Actix Web's variant

Actix Web solves the same problem as axum (accept any async function whose
arguments can be extracted) with the same pattern (a handler trait with a tag,
one impl per arity), and yet the details differ in almost every respect. Here
is its trait, from actix-web 4.20.0, `src/handler.rs` (quoted, not compiled):

```rust,ignore
pub trait Handler<Args>: Clone + 'static {
    type Output;
    type Future: Future<Output = Self::Output>;

    fn call(&self, args: Args) -> Self::Future;
}
```

And its impls, generated by a macro invoked once per arity, from
`factory_tuple! {}` to `factory_tuple! { A B C D E F G H I J K L M N O P }`
(arities 0 to 16):

```rust,ignore
macro_rules! factory_tuple ({ $($param:ident)* } => {
    impl<Func, Fut, $($param,)*> Handler<($($param,)*)> for Func
    where
        Func: Fn($($param),*) -> Fut + Clone + 'static,
        Fut: Future,
    {
        type Output = Fut::Output;
        type Future = Fut;

        #[inline]
        #[allow(non_snake_case)]
        fn call(&self, ($($param,)*): ($($param,)*)) -> Self::Future {
            (self)($($param,)*)
        }
    }
});
```

Compare with axum, one point at a time:

- **The tag is the argument tuple itself**, `(A, B)`, with no marker. There is
  no need for one, because Actix has a single extractor trait, `FromRequest`,
  so there is no `ViaParts`/`ViaRequest` choice to record.
- **`call` receives the arguments, already extracted**, as one tuple, and only
  spreads them into a call. The handler does no extraction at all.
- Because of that, **`type Future = Fut`**: the handler's future is the
  function's own future. No async block is written in the impl, so nothing
  unnameable needs boxing.
- **`Fn`, not `FnOnce`**, and `call(&self, ..)`: the handler is called through a
  shared reference, as many times as needed. (axum's `call` takes `self`, so
  axum clones the handler for each request and consumes the clone. actix-web
  clones it per request too, but only to move it into the request's future.)
- **No `Send` anywhere.** Neither the handler nor its future needs to be `Send`.

Where did extraction go? To the code that serves a request, which extracts the
whole argument tuple as *one* extractor and then calls the handler. In
actix-web 4.20.0 that is `handler_service`, also in `src/handler.rs`: its core
is `Args::from_request(&req, &mut payload).await`, followed by
`handler.call(data).await`. For that to work, a tuple of extractors must itself
be an extractor, and it is: `src/extract.rs` implements `FromRequest` for `()`
and, through a macro called `tuple_from_req!`, for tuples of 1 to 16
extractors.

### A miniature Actix

As with axum and Bevy, the clearest way to understand the design is to build a
small copy of it. The whole program is in `code/examples/ch09_mini_actix.rs`;
it is self-contained. Actix's extractor trait borrows the request and the
payload (the body, as a stream) and returns a future of its own type:

```rust
{{#include ../../code/examples/ch09_mini_actix.rs:from_request}}
```

The body extractor is where the two designs part ways. In axum, consuming the
body is a *type rule*: only the last argument may consume the request; the
others must implement `FromRequestParts` (Chapter 8). In Actix, the payload is
a value that the first body extractor takes, and whoever comes later finds it
empty:

```rust
{{#include ../../code/examples/ch09_mini_actix.rs:body}}
```

The real one works the same way. actix-web 4.20.0's documentation of
`FromRequest` says: "Note that the request payload can only be consumed by one
extractor." Its body extractors take the payload with `payload.take()` (in
`src/types/payload.rs`), and in actix-http 3.22.1 `Payload::take` replaces it
with `Payload::None`, a stream that yields no data.

Next, tuples. A tuple's `from_request` starts every element's extraction right
away, in order (so the first body extractor in the tuple is the one that gets
the body), and returns a future that polls all of them until every one has
finished:

```rust
{{#include ../../code/examples/ch09_mini_actix.rs:tuple_from_request}}
```

The miniature keeps each element's future in a `MaybeDone` (running or done)
and boxes the futures to keep the code short; actix-web's macro generates one
named future type per arity (`TupleFromRequest1` to `TupleFromRequest16`) and
uses pin projection instead of boxes, but the polling logic is the same: poll
every element that is not done yet, return `Pending` while any is pending, then
return the tuple. (One difference: actix-web returns an error as soon as one
element fails, while the miniature waits for all of them and then reports the
leftmost error.) The handler trait and its impls are the ones quoted above,
cut down to four arities:

```rust
{{#include ../../code/examples/ch09_mini_actix.rs:handler}}
```

And serving a request is extraction of the tuple, then the call:

```rust
{{#include ../../code/examples/ch09_mini_actix.rs:serve}}
```

Here are five handlers. Before you run them, predict which would be rejected by
axum, and what Actix does with each:

```rust
{{#include ../../code/examples/ch09_mini_actix.rs:handlers}}
```

```rust
{{#include ../../code/examples/ch09_mini_actix.rs:main}}
```

```text
{{#include ../../code/output/ch09_mini_actix.txt}}
```

All five compile, and each line of output tells part of the story:

- `body_first` takes the body *before* the path. In axum that is a type error
  (Chapter 8: a body extractor that is not last). In Actix it is fine: the order
  of arguments is just the order of extraction.
- `body_twice` asks for the body twice and gets it once. The first `Body` took
  the payload; the second found it empty, and nothing complained. axum would
  have rejected the handler at compile time; Actix turns the same mistake into a
  silent empty string at run time. That is the trade-off of moving a rule from
  the types into the values.
- `not_send` holds an `Rc` across an `.await`, the handler that axum rejected at
  the start of the chapter. Actix accepts it, because nothing asks for `Send`.
  This is not carelessness: in actix-web 4.20.0, `HttpServer::new` takes a
  factory closure that must be `Send` (`src/server.rs`), and the documentation
  of `HttpServer::workers` says that this factory "will be instantiated at least
  once per worker". Each worker thread builds its own `App`, with its own
  handlers. Since nothing makes the handlers or their futures `Send`, Rust
  itself guarantees that they stay on the thread that created them.
- The tags: `echo` was registered with the tag `(ReqPath, Body)`, the tuple of
  its argument types, and `index` with `()`. No marker, no `((),)` trick for the
  zero-arity case (Chapter 8): with the arguments themselves as the tag, every
  arity already has a different tuple length, and the tags cannot collide.

Here is the comparison in one place:

| | axum 0.8.9 | Actix Web 4.17.0 |
|---|---|---|
| tag | `(M, T1, .., Tn)`, marker `M` | `(T1, .., Tn)` |
| extractor traits | two: parts, and whole request | one, `FromRequest` |
| who extracts | `Handler::call`, inside its future | the service, via the tuple's `FromRequest` |
| handler's future | boxed async block | the function's own future |
| body rule | compile time: only the last argument | run time: taken once |
| `Send` | required everywhere | not required |

## Sequential or joined extraction

The two designs also extract in a different *order*, and the difference is
observable. axum's handler impl awaits each extractor before it starts the next
one; Actix's tuple extractor starts them all and polls them together. To see it,
`code/examples/ch09_extraction_order.rs` defines a lookup that has to wait once,
like a database query, and logs when it starts and ends:

```rust
{{#include ../../code/examples/ch09_extraction_order.rs:lookup}}
```

Two mini-axum extractors use it, and a handler takes both:

```rust
{{#include ../../code/examples/ch09_extraction_order.rs:extractors}}
```

For the Actix side, a two-element `join` does what `tuple_from_req!` does for
pairs:

```rust
{{#include ../../code/examples/ch09_extraction_order.rs:join}}
```

Predict the two logs before you read them. In each, when does `Tenant: start`
appear?

```rust
{{#include ../../code/examples/ch09_extraction_order.rs:main}}
```

```text
{{#include ../../code/output/ch09_extraction_order.txt}}
```

With axum, `Tenant` does not start until `User` is done: while `User` waits,
nothing else happens for this request. With the join, both lookups start before
either finishes, so their waiting overlaps. If each lookup were a 10 ms query,
the first design would spend 20 ms on extraction and the second about 10 ms.

Does that make Actix's order better? Not by itself. Sequential extraction lets
an extractor depend on what an earlier one did: each axum parts extractor
receives `&mut Parts`, so it can read what the previous ones left there, and the
first rejection stops everything, so later extractors never run for a request
that is already lost. Joined extraction gives up that dependence for
concurrency, and an Actix extractor that needs another one's result must
extract it itself. Chapter 17 comes back to this choice and gives the two
shapes their names.

## Common confusions

- **"`async fn hello() -> &'static str` returns a string."** It returns a
  future whose output is a string. That is why a plain `fn` returning a string
  is not a handler, and why the handler trait has an associated `Future` type.
- **"Boxing the future is a performance bug."** It is one small allocation per
  request, which axum makes too, in exchange for a type the router can store.
  Value handlers avoid it because their future type has a name; Actix avoids it
  because its handler does no extraction.
- **"`Send` means the handler runs on several threads at once."** It means the
  future may *move* to another thread between two polls. Using the same value
  from several threads at once is what `Sync` is about.
- **"The `Rc` is not used after the `.await`, so it cannot matter."** It is
  still dropped at the end of its scope, after the `.await`, so the compiler
  stores it, as the words "maybe used later" admit. End the scope before the
  `.await`, or use a `Send` type.
- **"Actix does not require `Send`, so it is single-threaded."** It starts
  several worker threads (by default, as many as
  `std::thread::available_parallelism()` reports). Each worker builds its own
  `App` from the factory, and futures stay on the worker that started them.
- **"`block_on` is how you run axum."** It is how this book runs mini-axum,
  whose futures never wait for anything. A real server needs a real executor,
  such as Tokio, that sleeps until a waker is called.

## Summary

- Every `async fn` returns its own anonymous future type. Handler impls read it
  off the function as one more inferred type parameter, `Fut`.
- A handler trait names its future with an associated type. The future of the
  async block that extracts, calls and converts has no name, and `impl Trait`
  in associated types is unstable (E0658), so mini-axum and axum 0.8.9 box it:
  `Pin<Box<dyn Future<Output = Response> + Send>>`.
- An executor polls a future until it returns `Ready`; a future that returns
  `Pending` arranges to be woken. Futures are lazy: nothing runs until the first
  poll.
- Multi-threaded executors may move a task between threads at every `.await`,
  so axum requires `Send` for handlers, extractors and futures. When a handler
  is rejected without explanation, check its future with a `require_send`
  helper: the full diagnostic names the value held across the `.await`.
- Extractor traits declare `-> impl Future<Output = ..> + Send`, not
  `async fn`, so that generic code can rely on `Send`; implementations may still
  use `async fn`.
- Handlers can be `async fn`s, closures returning async blocks, or async
  closures (Rust 1.85), with every argument type written out.
- Actix Web uses the argument tuple as the tag, extracts the tuple as one
  extractor before calling, keeps the function's own future, takes the body at
  run time, and needs no `Send`, because each worker builds its own `App`.
- axum extracts arguments one after another; Actix polls them together. The
  first allows dependence and early exit, the second overlaps waiting.

## Exercises

1. The handler in `ch09_block_on` awaits one `NotYet { remaining: 2 }`. Predict
   how many polls `block_on` needs for a handler that awaits
   `NotYet { remaining: 1 }` twice, one after the other. Then check.
   *Hint:* count the polls that end in `Pending`, then add the one that ends in
   `Ready`.
2. A handler adds a note to a global `static NOTES: Mutex<Vec<String>>`, then
   calls another async function, then returns the number of notes. Write it the
   natural way, with the `MutexGuard` in a variable, and predict whether its
   future is `Send`. Check with `require_send`, read the diagnostic, and fix the
   handler.
   *Hint:* look at what `std::sync::MutexGuard` implements, and at which
   variables are in scope at the `.await`.
3. Add an extractor `BodyLen` to the Actix miniature that reports the length of
   the body *without* taking it. What does a handler see with the arguments
   `(BodyLen, Body)`, and with `(Body, BodyLen)`? Write the program to check.
   *Hint:* the elements of a tuple call `from_request` left to right, and the
   payload changes along the way.
4. Explain why mini-axum's per-arity impls cannot say `type Future = Fut`, like
   Actix's, even though both have the function's future type available as
   `Fut`.
   *Hint:* compare what `call` does in each design before the function is
   called.
5. Write a mini-axum extractor `ApiKey` that reads the `x-api-key` header,
   pretends to look it up (await a future that is pending once), and rejects
   the request with `401` and a message when the header is missing or does not
   start with `k-`. Use it in a handler and send it three requests.
   *Hint:* implement `FromRequestParts<S>` for `S: Send + Sync` with an
   `async fn`, and choose a rejection type that already implements
   `IntoResponse`, such as `(StatusCode, &'static str)`.
