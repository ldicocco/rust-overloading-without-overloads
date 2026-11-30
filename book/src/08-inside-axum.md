# Inside Axum: Extractors, Markers and the Router

Here is a small web service that keeps notes. It has a health check, a route
that lists the notes or adds one, and a route that shows one note by number:

```rust
{{#include ../../code/examples/ch08_notes_service.rs:handlers}}
```

```rust
{{#include ../../code/examples/ch08_notes_service.rs:router}}
```

If you have used axum, this is axum: `Router::new().route(..)`, `get(list)`,
`.post(create)`, extractors such as `State` and `Path` destructured in the
parameter list, handlers that return a string, a status and a string, or a
`Result`. It is in fact mini-axum, the library in `code/crates/mini-axum`, which
reproduces axum's handler machinery with the same traits and the same type
parameters, and nothing else. Sending it a few requests
(`code/examples/ch08_notes_service.rs`):

```rust
{{#include ../../code/examples/ch08_notes_service.rs:requests}}
```

```text
{{#include ../../code/output/ch08_notes_service.txt}}
```

Everything in this chapter is a variation on Chapter 7. The context is a
request; the extractors are `Path`, `State`, `String` and the others; the
handler trait has a tag; there is one blanket impl per arity; the router erases
the handlers. But axum adds three twists, and each one teaches something new
about the pattern. A request has a body that can be read only once, so there
are two kinds of extractors, and a *marker* type keeps them apart. The
application state has its own type, which flows through every trait, so
erasure happens in two steps. And handlers are `async`, which Chapter 9 looks
at closely; in this chapter, read `async fn` as "a function", and `.await` as
"wait for the result".

**In this chapter you will learn:**
- why axum has two extractor traits, `FromRequestParts` and `FromRequest`, and
  how the position of an argument decides which one it needs
- what the marker parameter `M` (`ViaParts`, `ViaRequest`) is for, and why
  coherence demands it
- how axum's per-arity impl is built from an initial segment and a last
  element, and the three families of handlers
- how to write your own extractors, and how `Option`, `Result` and `State` with
  `FromRef` work, including what changed in axum 0.8
- how `IntoResponse` overloads what a handler may return
- how the router erases a handler in two steps, with a function pointer and
  with `with_state`, and why `HandlerService` keeps the tag in a
  `PhantomData<fn() -> T>`
- how to read the errors axum produces for handlers that do not fit, and what
  `#[diagnostic::do_not_recommend]` changes in them

## mini-axum and axum

mini-axum follows axum 0.8.9 and axum-core 0.5.6, the latest versions at the
time of writing, as closely as a library without HTTP can. The excerpts of
mini-axum in this chapter are included from its source; excerpts of axum
itself are quoted, and marked as not compiled.

| | axum 0.8.9 | mini-axum |
|---|---|---|
| handler trait | `Handler<T, S>`, tag `T`, state `S` | the same |
| extractor traits | `FromRequestParts<S>`, `FromRequest<S, M>` | the same, same markers |
| async | handlers and extractors return futures | the same |
| request body | a stream (`axum::body::Body`) | a `String` |
| `Path`, `Query`, `Form` | deserialized with serde | small traits of their own |
| routing | a radix tree, Tower services, middleware | a list, no middleware |
| erasure | `MakeErasedHandler`, `with_state` | the same structure |
| runtime | Tokio | `block_on`, ten lines |

Where the two differ in a way that matters for the lesson, the text says so.

## Two kinds of extractors

In Chapter 7 every extractor received `&mut Message` and could look at all of
it. A request is different in one important way: its body may be large, may
arrive slowly over the network, and can be read only once. If two extractors in
the same handler both wanted the body, the second would find it gone. Axum's
answer is to give extractors two different traits, depending on whether they
need the body (`code/crates/mini-axum/src/extract.rs`):

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:traits}}
```

A `FromRequestParts` extractor receives `&mut Parts`: the method, the path, the
query string, the headers, everything except the body. It borrows them, so any
number of such extractors can run one after the other. A `FromRequest`
extractor receives the whole `Request` *by value*, body included, and consumes
it. Both receive a reference to the application state `S`, and both name a
`Rejection` type: what the handler returns instead of running when extraction
fails, exactly like the error reply of Chapter 7's extractors. The
`-> impl Future<Output = ...> + Send` is how an async method is declared in a
trait when its future must be sendable between threads; Chapter 9 explains it.
Implementations simply write `async fn`.

Here is a parts extractor, the request's method:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:method}}
```

and two body extractors: the body as a `String`, and the body parsed with
`FromStr`:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:body}}
```

The rule for handlers follows: **every argument except the last must be a parts
extractor; the last may be either kind.** Only the last argument may consume the
body, and nothing runs after it.

### Every parts extractor may come last

A handler with a single argument, `async fn method(Method(m): Method)`, has a
parts extractor in the last position. For the rule to be simple to state in
types, we want "may be either kind" to mean "implements `FromRequest`". So every
parts extractor must also implement `FromRequest`, and a blanket impl does it:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:via_parts}}
```

It splits the request, throws away the body, and asks the parts extractor. The
impl is not for `FromRequest<S>` but for `FromRequest<S, ViaParts>`. Look again
at the trait: it has a second type parameter, `M`, with a default,
`M = ViaRequest`. So `impl FromRequest<S> for String` above is really
`impl FromRequest<S, ViaRequest> for String`, and the blanket impl is the only
impl with `ViaParts`. The two markers are empty enums, types with no values at
all, because they exist only to be type arguments:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:markers}}
```

These are the same in axum-core 0.5.6 (`src/extract/mod.rs`), except that
there they live in a private module, so that users cannot name them.

### Why the marker?

What would happen without `M`? Here is the same pair of impls, with a
single-parameter `FromRequest` (a self-contained program,
`code/compile_fail/ch08_no_marker_overlap.rs`):

```rust
{{#include ../../code/compile_fail/ch08_no_marker_overlap.rs:impls}}
```

Before you read the diagnostic, remember Chapter 7's step 3: two impls whose
heads could unify were accepted, because the compiler could prove that no tuple
implements `FromMessage`. Here the compiler would need to prove that `String` is
not a parts extractor. It is not, in this crate. Does it compile?

```text
{{#include ../../code/compile_fail/ch08_no_marker_overlap.stderr}}
```

It does not, and the note says why: "downstream crates may implement trait
`FromRequestParts<_>` for type `std::string::String`". The difference from
Chapter 7 is the state parameter. `FromMessage` had no type parameters, so only
its own crate could implement it for a type that crate did not own. But
`FromRequestParts<S>` mentions `S`, and the orphan rules let a crate implement
a foreign trait for a foreign type when one of the trait's type arguments is
local to that crate (there are further conditions on type parameters, which do
not matter here; Chapter 6 states them). A crate that uses axum with its own
`AppState` is allowed to write `impl FromRequestParts<AppState> for String`. If
one did,
`String` would be a `FromRequest<AppState>` twice: once as a body extractor and
once through the blanket impl. The compiler cannot know that nobody will, so it
rejects the pair now.

With the marker, the two impls implement *different traits*:
`FromRequest<S, ViaParts>` and `FromRequest<S, ViaRequest>` can never be the
same trait reference, whatever `S` and `T` are. This is the tag trick of
Chapter 7, one level down: the marker records *which impl* made a type a
`FromRequest`.

## The per-arity impl

With two kinds of extractors, the handler impls cannot treat all their
arguments alike, as Chapter 7's did. Here is mini-axum's macro
(`code/crates/mini-axum/src/handler.rs`), which is nearly verbatim axum
0.8.9's `impl_handler!` (`src/handler/mod.rs`):

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:impl_handler}}
```

The macro's input is not one list but two parts:
`[$($ty:ident),*], $last:ident`, an *initial segment* in brackets and a *last
element*. The bounds treat them differently: every `$ty` must be
`FromRequestParts<S>`, and `$last` must be `FromRequest<S, M>`. Position is the
type rule. The body does what the bounds promise: it splits the request into
parts and body, runs the initial extractors on `&mut parts`, one after the
other, returning the first rejection; puts the request back together; runs the
last extractor on it; and calls the function, awaiting its future and turning
the result into a response.

The tag is `(M, $($ty,)* $last,)`: the marker first, then the argument types. A
one-argument handler has the tag `(M, T1)`, a two-argument handler
`(M, T1, T2)`. The marker `M` appears only in the bound on the last argument,
`$last: FromRequest<S, M>`, so the compiler infers it from *which* impl the last
argument has. That is why it must be in the tag: a parameter of an impl that
appears in no type and no trait argument would be unconstrained (E0207, as in
Chapter 7).

The last line generates the impls for 1 to 16 arguments with the
`all_tuples_split!` macro of `overload-macros` (Chapter 13 shows how it works).
It invokes `impl_handler!([], T1);`, then `impl_handler!([T1], T2);`, and so on
up to `impl_handler!([T1, ..., T15], T16);`. Axum writes those sixteen lines out
in a macro of its own (axum 0.8.9, `src/macros.rs`):

```rust,ignore
macro_rules! all_the_tuples {
    ($name:ident) => {
        $name!([], T1);
        $name!([T1], T2);
        $name!([T1, T2], T3);
        // ... up to
        $name!([T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, T15], T16);
    };
}
```

The program `code/examples/ch08_handler_families.rs` prints the tags the
compiler infers (with a helper like Chapter 7's `tag_of`, whose second type
parameter is the state, and which strips module paths from the names):

```rust
{{#include ../../code/examples/ch08_handler_families.rs:handlers}}
```

```rust
{{#include ../../code/examples/ch08_handler_families.rs:tags}}
```

Predict the first five before you look; the sixth comes later.

```text
{{#include ../../code/output/ch08_handler_families.txt:1:6}}
```

`method` has one argument, a parts extractor in the last position, so it uses
the blanket impl and its marker is `ViaParts`. `echo` ends with the body,
`String`, whose impl is the `ViaRequest` one. `both` ends with another parts
extractor, `Headers`: `ViaParts`. `item` ends with `String` again. The marker
tells you how the *last* argument is extracted; the other arguments are always
parts extractors.

### A body extractor that is not last

Swap the arguments of `echo` so that the body comes first
(`code/compile_fail/ch08_body_not_last.rs`):

```rust
{{#include ../../code/compile_fail/ch08_body_not_last.rs:bad}}
```

```text
{{#include ../../code/compile_fail/ch08_body_not_last.stderr}}
```

Read it from the top. The type in the message,
`fn(String, Method) -> impl Future<Output = String> {echo}`, is the type of the
function item `echo`: an `async fn` returns a future, which the compiler writes
as `impl Future<Output = String>`. `Handler<_, _>` is the bound it could not
prove; both the tag and the state are unknown, because no impl applied. The
`note` is not from the compiler: it is mini-axum's own text, attached to the
`Handler` trait with `#[diagnostic::on_unimplemented]`:

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:handler_trait}}
```

Axum attaches a note to its `Handler` trait the same way (axum 0.8.9,
`src/handler/mod.rs`): "Consider using `#[axum::debug_handler]` to improve the
error message". The last part of the diagnostic shows the bound in `post` that
required `Handler<T, S>`, quoting mini-axum's source (the path is relative to
`code/`).

The reason it fails is the rule we derived: `String` is in the initial segment,
so it must be a `FromRequestParts`, and it is not. Notice what this means: the
compiler guarantees that the body is consumed last. In Chapter 9 you will see a
framework, Actix Web, that enforces the same thing at run time instead.

### An argument that is not an extractor, and too many arguments

The other two classic mistakes from Chapter 7 look the same here. A plain `u32`
where `Path<u32>` was meant (`code/compile_fail/ch08_not_an_extractor.rs`):

```rust
{{#include ../../code/compile_fail/ch08_not_an_extractor.rs:bad}}
```

```text
{{#include ../../code/compile_fail/ch08_not_an_extractor.stderr}}
```

And a handler with seventeen arguments, one more than the largest arity
(`code/compile_fail/ch08_too_many_arguments.rs`):

```text
{{#include ../../code/compile_fail/ch08_too_many_arguments.stderr:1:17}}
```

The function type is so long that the compiler shortened it, printing its
return type as `_`; two final notes, omitted here, say that the full type was
written to a file (Chapter 18 explains them). As in Chapter 7, the arity cap and
a bad argument produce the same error. Count the arguments.

## Three families of handlers

Axum's handler impls come in three families, kept apart by the shapes of their
tags. The impls for 1 to 16 arguments have tags with at least two elements,
`(M, T1, ...)`. The impl for no arguments uses a one-element tuple:

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:arity_zero}}
```

Any tag whose shape differs from the others would do; axum's choice is `((),)`,
and mini-axum copies it. `hello` in the program above got exactly that tag.

The third family is the surprising one: a handler does not have to be a
function. Any value that can be turned into a response, and cloned, is a
handler that ignores the request and returns a clone of itself:

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:value_handler}}
```

Its tag is a marker type of its own, `IntoResponseHandler`, an empty enum that
no tuple can unify with. Axum 0.8.9 has the same impl, with the marker in a
private module (`src/handler/mod.rs`). The last line of the tags above shows it,
and so do the routes below:

```rust
{{#include ../../code/examples/ch08_handler_families.rs:values}}
```

```text
{{#include ../../code/output/ch08_handler_families.txt:7:9}}
```

`get("pong")` and `get((StatusCode(418), "short and stout"))` are routes whose
handler is a constant response. No function, no closure, no extractor, and the
same `get`.

## Writing extractors

An extractor is anything that implements one of the two traits, and writing one
is how you teach axum about your application. Here are two parts extractors
(`code/examples/ch08_custom_extractors.rs`). The first reads a header and works
in any application:

```rust
{{#include ../../code/examples/ch08_custom_extractors.rs:user_agent}}
```

The bound `S: Send + Sync` is not decoration, at least not its `Sync` half. The
`async fn` returns a future that holds `&S` while it runs, and the trait
requires that future to be `Send`; a `&S` is `Send` only when `S` is `Sync`.
`Send` is not needed here, but axum's own extractors carry the same pair of
bounds, and `get` and the router require both of the state anyway.

The second extractor checks an API key against the application state, so it
needs a particular state type, and implements the trait for that type only:

```rust
{{#include ../../code/examples/ch08_custom_extractors.rs:api_key}}
```

`ApiKey` carries no data. Like the `Admin` guard of Chapter 7, its existence in
a handler's argument list is the check:

```rust
{{#include ../../code/examples/ch08_custom_extractors.rs:handler}}
```

```rust
{{#include ../../code/examples/ch08_custom_extractors.rs:requests}}
```

What do the four requests return? The second has the right key but no user
agent; the fourth has a user agent but no key.

```text
{{#include ../../code/output/ch08_custom_extractors.txt}}
```

Extraction runs left to right and stops at the first rejection, so the fourth
request is turned away by `ApiKey` before `UserAgent` is even asked. If you
want a particular check to run first, put its extractor first.

### Optional extraction: `Option<T>`

Some inputs are optional: a page number in the query string, for instance. In
axum 0.7 the answer was simple and dangerous: `Option<T>` was an extractor for
*every* extractor `T`, and it turned any rejection into `None`. From
axum-core 0.4.5 (the version axum 0.7.9 uses), `src/extract/mod.rs`:

```rust,ignore
#[async_trait]
impl<S, T> FromRequestParts<S> for Option<T>
where
    T: FromRequestParts<S>,
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Option<T>, Self::Rejection> {
        Ok(T::from_request_parts(parts, state).await.ok())
    }
}
```

(The `#[async_trait]` attribute comes from the async-trait crate, which axum 0.7
used for async methods in traits.) The `.ok()` is the problem: a page number
that is present but malformed became `None`, and the handler silently showed
the first page. Axum 0.8 changed this. `Option<T>` is now an extractor only
when `T` implements a separate trait, `OptionalFromRequestParts` (or, for a
body extractor, `OptionalFromRequest`; both are in axum-core 0.5.6,
`src/extract/option.rs`), whose method itself returns an `Option` (inside its
`Result`), so each extractor decides what "absent" means, and a malformed value
can still be rejected. mini-axum follows axum 0.8 for parts extractors, and
leaves out the body variant:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:optional}}
```

In use (`code/examples/ch08_optional_and_result.rs`):

```rust
{{#include ../../code/examples/ch08_optional_and_result.rs:paging}}
```

```text
{{#include ../../code/output/ch08_optional_and_result.txt:1:3}}
```

Absent gives `None`, present gives `Some`, malformed is rejected. What about an
extractor that did not opt in? `Method` has no `OptionalFromRequestParts` impl
(`code/compile_fail/ch08_option_not_opted_in.rs`):

```rust
{{#include ../../code/compile_fail/ch08_option_not_opted_in.rs:bad}}
```

```text
{{#include ../../code/compile_fail/ch08_option_not_opted_in.stderr}}
```

The diagnostic is the familiar one, and it says nothing about
`OptionalFromRequestParts`: to understand it you have to know that `Option<T>`
needs an opt-in. Axum's comment on its own `Option` impl explains why it, too,
hides the impl from diagnostics (axum-core 0.5.6, `src/extract/option.rs`):
"Compiler hint just says that there is an impl for Option<T>, not mentioning
the bounds, which is not very helpful." We come back to this trade-off at the
end of the chapter.

### Seeing the rejection: `Result<T, T::Rejection>`

The other way to handle a failing extractor is to let the handler see the
rejection. `Result<T, T::Rejection>` is an extractor that never fails:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:result}}
```

```rust
{{#include ../../code/examples/ch08_optional_and_result.rs:result}}
```

```text
{{#include ../../code/output/ch08_optional_and_result.txt:4:5}}
```

The first request sent a user agent and the second did not; the handler ran both
times. The error type in the handler's signature must be exactly the
extractor's `Rejection`, here `(StatusCode, &'static str)`.

## Overloading on the return type: `IntoResponse`

Handlers in the notes service returned `&'static str`, `String`,
`(StatusCode, String)` and `Result<String, (StatusCode, String)>`. The handler
impls accept them all because the only requirement on the result is
`Res: IntoResponse`, and `IntoResponse` is implemented for many types:

```rust
{{#include ../../code/crates/mini-axum/src/response.rs:into_response}}
```

This is overloading on what a function returns, seen from the other side.
Chapter 3's `parse` and `collect` let the *caller* choose the return type, and
the trait builds it. Here the *handler* chooses, and the trait converts it into
the one type the framework needs. The impls compose: `(StatusCode, R)` works for
any `R` that is itself a response, and `Result<T, E>` for any two response types
(`code/examples/ch08_into_response.rs`):

```rust
{{#include ../../code/examples/ch08_into_response.rs:handlers}}
```

```text
{{#include ../../code/output/ch08_into_response.txt}}
```

`()` is "204 No Content", a bare status has an empty body, and a `Response` built
by hand passes through untouched, headers and all.

## State, and parts of it

Chapter 7's bot shared values through a map from types to values, and a missing
value was only discovered when a command ran. Axum makes the state part of the
types: a router of type `Router<S>` holds handlers that need a state of type
`S`, and the state reaches every extractor as `&S`. The extractor `State<T>`
gives a handler a clone of it, or of a part of it:

```rust
{{#include ../../code/crates/mini-axum/src/extract.rs:state}}
```

`State<T>` works in a router with state `S` whenever `T: FromRef<S>`. The
blanket impl makes the whole state available (when it is `Clone`), and an
application adds impls for the parts it wants to hand out separately
(`code/examples/ch08_from_ref.rs`):

```rust
{{#include ../../code/examples/ch08_from_ref.rs:state}}
```

```rust
{{#include ../../code/examples/ch08_from_ref.rs:handlers}}
```

```text
{{#include ../../code/output/ch08_from_ref.txt}}
```

`users` sees only the database, `motd` only the configuration, and
`everything` the whole state. Axum's `FromRef` is the same trait with the same
blanket impl (axum-core 0.5.6, `src/extract/from_ref.rs`), and axum's
documentation shows how to derive the field impls with `#[derive(FromRef)]` from
axum-macros (axum 0.8.9, `src/lib.rs`).

### Who decides the state type?

Nobody wrote `Router<AppState>` in the notes service: `Router::new()` creates a
`Router<S>` for some `S` the compiler must infer. Usually `with_state(state)`
settles it. But inference can settle it earlier, and somewhere surprising.
Suppose we forget the `FromRef` impl for `Config`
(`code/compile_fail/ch08_state_inferred.rs`):

```rust
{{#include ../../code/compile_fail/ch08_state_inferred.rs:bad}}
```

You would expect an error about `FromRef`. Instead:

```text
{{#include ../../code/compile_fail/ch08_state_inferred.stderr}}
```

"Expected `Config`, found `AppState`", at the call to `with_state`. Here is the
story. To check `get(motd)`, the compiler needs `State<Config>` to be an
extractor for the router's state `?S`, which needs `Config: FromRef<?S>`. There
is exactly one impl of `FromRef` that could produce that, the blanket
`impl<T: Clone> FromRef<T> for T`, and it applies only if `?S = Config`. With a
single candidate, the compiler takes it: the router's state is `Config`. Then
`with_state` is handed an `AppState`, and that is the mismatch. The compiler is
right, and the error points at the place where the inferred type and the actual
type collide, not at the place where the inference happened. This is
*inference by unique candidate* (Chapters 6 and 16), and it explains many
puzzling errors in frameworks built on traits.

If the state type is fixed before the handler is checked, the missing impl is
reported where it belongs (`code/compile_fail/ch08_state_without_from_ref.rs`
spells out the state type in `get::<_, _, AppState>`, which you would not
normally write):

```text
{{#include ../../code/compile_fail/ch08_state_without_from_ref.stderr}}
```

Either way, the fix is the `impl FromRef<AppState> for Config` that
`ch08_from_ref.rs` has.

## The router: erasing in two steps

Chapter 7's bot erased each handler in one step, when it was registered. Axum
cannot, because of the state. When you write
`Router::new().route("/", get(handler))`, the state does not exist yet: it
arrives later, in `with_state`, and it might even be a different router's
state, merged in later. So the router forgets the handler's type and its tag at
`get`, but must keep the state type `S` until `with_state` provides a value of
it. Then it forgets `S` too.

![The erasure steps of a handler in mini-axum and axum. `get` infers the tag and erases the handler's type and its tag, leaving a value that needs a state of type `AppState`; `with_state` supplies the state and erases its type.](../images/ch08-erasure.svg)

### Step 1: `get` forgets the handler and the tag

`get(handler)` builds a method router holding one `BoxedIntoRoute<S>`
(`code/crates/mini-axum/src/routing.rs`):

```rust
{{#include ../../code/crates/mini-axum/src/routing.rs:erased}}
```

`MakeErasedHandler` is the clever part. It holds the handler, and a function
pointer `fn(H, S) -> Route` that knows how to turn the handler and a state into
a finished route. The pointer comes from the closure in `from_handler`:
`|handler, state| Route::new(Handler::with_state(handler, state))`. That closure
captures nothing, so it can be coerced to a plain function pointer, and it is
written inside `from_handler<H, T>`, where `H: Handler<T, S>` is known. So the
code behind the pointer knows the tag, while the *type* `MakeErasedHandler<H, S>`
does not mention `T` at all. The tag has been compiled into a function.
Boxing it as a `dyn ErasedIntoRoute<S>` then forgets `H` as well, and what
remains is `BoxedIntoRoute<S>`: a value that still needs a state of type `S`.
Axum 0.8.9 does exactly this, in `src/boxed.rs`:

```rust,ignore
pub(crate) struct MakeErasedHandler<H, S> {
    pub(crate) handler: H,
    pub(crate) into_route: fn(H, S) -> Route,
}
```

created with `into_route: |handler, state| Route::new(Handler::with_state(handler, state))`.

Why a function pointer next to the handler, rather than a boxed closure that
captures the handler? Because a router must be cloneable, and so must
everything in it. `clone_box` clones the handler (every handler is `Clone`) and
copies the pointer (function pointers are `Copy`). A `Box<dyn Fn(S) -> Route>`
could not be cloned at all.

### Step 2: `with_state` forgets the state

A method router collects these values by HTTP method, and a router collects
method routers by path:

```rust
{{#include ../../code/crates/mini-axum/src/routing.rs:method_router}}
```

```rust
{{#include ../../code/crates/mini-axum/src/routing.rs:router}}
```

`with_state` walks over every endpoint and calls its function pointer with a
clone of the state. The function behind the pointer first calls
`Handler::with_state`, which pairs the handler with the state:

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:handler_service}}
```

`HandlerService` must have `T` as a type parameter. Its `call` method is
implemented under the bound `H: Handler<T, S>`, and that impl, like any impl,
may only use type parameters that appear in its self type or trait (E0207 again,
Chapter 7). But a `HandlerService` holds no value of type `T`, so the field is a
`PhantomData`, and of the possible spellings axum chose `PhantomData<fn() -> T>`
(axum 0.8.9, `src/handler/service.rs`, has the same field). A `fn() -> T` is
always `Send` and `Sync`, so the tag cannot make the service unsendable; it is
covariant in `T`; and it does not tell the compiler that the service owns a
`T` that might need dropping. Chapter 6 compares the alternatives.

Then `Route::new` boxes the service into a closure that takes a request and
returns a future:

```rust
{{#include ../../code/crates/mini-axum/src/routing.rs:route}}
```

Here, finally, `T` disappears from the types. And here is where `T: 'static`
comes from: the boxed closure owns a `HandlerService<H, T, S>`, whose type
mentions `T`, and a `dyn Fn` in an `Arc` with no lifetime written must be
`'static` (Chapter 7, exercise 6, reproduces the error you get without it). That
is why `get` requires `T: 'static`, in axum as here.

`with_state` returns a `Router<S2>` for *any* `S2`, not only `Router<()>`. A
router whose state has been supplied needs no state, so it can pretend to need
any state, and be merged into a bigger router with a different state type. In
the common case `S2` is inferred as `()`, and a `Router<()>`, which is what
`Router` means by default, can serve requests:

```rust
{{#include ../../code/crates/mini-axum/src/routing.rs:dispatch}}
```

### Watching the types shrink

The program `code/examples/ch08_erasure_steps.rs` takes these steps one at a
time and prints the type of the value after each, with module paths stripped:

```rust
{{#include ../../code/examples/ch08_erasure_steps.rs:by_hand}}
```

```rust
{{#include ../../code/examples/ch08_erasure_steps.rs:router}}
```

```text
{{#include ../../code/output/ch08_erasure_steps.txt}}
```

The handler's type is the function item `greet`. After `with_state`, the
service's type contains everything: the handler, the tag
`(ViaParts, State<AppState>, Path<String>)` and the state type. After
`Route::new`, nothing is left. Along the router path, `get(greet)` has already
lost the handler and the tag (`MethodRouter<AppState>`), and
`Router::with_state` loses the state type (`Router`, which is `Router<()>`).

## When the compiler cannot choose the marker

The marker is inferred, and inference needs a unique candidate. What if a type
is both kinds of extractor? Here is one: the length of the path when used as a
parts extractor, the length of the body when used as a body extractor
(`code/compile_fail/ch08_ambiguous_marker.rs`):

```rust
{{#include ../../code/compile_fail/ch08_ambiguous_marker.rs:both}}
```

Both impls are fine, and they do not overlap: one is for `ViaRequest`, and the
blanket impl gives `ViaParts`. The trouble starts when `Length` is the *last*
argument of a handler:

```rust
{{#include ../../code/compile_fail/ch08_ambiguous_marker.rs:bad}}
```

```text
{{#include ../../code/compile_fail/ch08_ambiguous_marker.stderr}}
```

This is E0283, "type annotations needed". The first label says the compiler
cannot infer the type parameter `T` of `post`, the tag. The first note says why:
"multiple `impl`s satisfying `Length: FromRequest<(), _>` found": ours, and
(in the note below it) the blanket one in mini-axum. The `_` is the marker, and
`()` is the state, inferred from the `Router` that `app` returns. The
"required for" note shows how far inference got: the tag is `(_, Length)`,
everything known but the marker. The
`help` at the end suggests writing the tag by hand, `post::<_, (M, Length), ()>`,
where `M` stands for the marker you would have to choose. In mini-axum you
could write `ViaRequest` there. In axum you cannot even do that: the marker
types are in a private module. The real fix is a design decision: a type should
be one kind of extractor, or the other.

In any position but the last, `Length` is fine: there only `FromRequestParts`
is required, and it has one impl. Exercise 4 checks this.

## Handlers must be `Clone`

Like Chapter 7's handlers, axum's are taken as `FnOnce + Clone`, and a router
clones a handler for every request. A closure that captures something that is
not `Clone` is therefore not a handler (`code/compile_fail/ch08_not_clone.rs`):

```rust
{{#include ../../code/compile_fail/ch08_not_clone.rs:bad}}
```

```text
{{#include ../../code/compile_fail/ch08_not_clone.stderr}}
```

Compare this with the same mistake in Chapter 7. There, the compiler named the
culprit: "`Greeting: Clone` is not satisfied", with a note pointing at the
capture and a suggestion to derive `Clone`. Here it says only that the closure
does not implement `Handler<((),), ()>`. It got further than with the other
errors (it knows the tag is `((),)`, the arity-zero family, and that the state
is `()`), but it does not say why the impl does not apply. The difference is one
attribute on the impls: `#[diagnostic::do_not_recommend]`.

## Helping the diagnostics

Every error in this chapter that said a handler did not implement `Handler`
carried the note written in `#[diagnostic::on_unimplemented]` on the `Handler`
trait. That attribute lets a
trait's author add a message, a label or notes to the error reported when the
trait is not implemented. It is the cheapest help a library can give, and axum
uses it for `Handler`.

`#[diagnostic::do_not_recommend]` goes on an impl, and tells the compiler not to
explain an error *through* that impl: not to say "this impl would apply if only
this bound held". Axum 0.8.9 puts it on its handler impls, and axum-core 0.5.6
on several extractor impls, such as the `Option<T>` impls discussed above. The
reason is that
with sixteen candidate impls, each with half a dozen bounds, the compiler's
explanation is often long and points at the wrong impl. The price is what you
just saw: when the explanation would have been right, as for the missing
`Clone`, it is gone too. Chapter 18 compares the same error with and without
the attribute.

For the hard cases, axum offers a third tool: the `#[debug_handler]` attribute
macro, from the axum-macros crate (re-exported by axum 0.8.9 as
`axum::debug_handler` with the `macros` feature). It reads the handler's
signature and generates a separate check for every argument and for the return
type, so that the compiler reports the one that fails, in terms of that
argument. It is the "check one argument at a time" idea of Chapter 7, automated.
Chapter 18 builds a declarative version of it.

## Common confusions

- **"`FromRequest` is for body extractors only."** Every parts extractor is a
  `FromRequest` too, through the blanket impl with the marker `ViaParts`. That
  is what lets a parts extractor be the last argument.
- **"I have to write the marker."** You never do. It is inferred from the last
  argument, like the rest of the tag; in axum the marker types are private and
  cannot even be named.
- **"`Option<T>` turns any failure into `None`."** That was axum 0.7. In
  axum 0.8, `Option<T>` works only for extractors that implement
  `OptionalFromRequestParts` (or `OptionalFromRequest`, for body extractors),
  and each of them decides what "absent" means.
- **"`State` is shared, so I can mutate it."** The state is cloned for every
  request. Share mutable data through an `Arc<Mutex<..>>` (or another
  synchronized type) inside the state, as the notes service does.
- **"`Router<()>` is a router without state."** It is a router that needs no
  more state. Its handlers may well have used an `AppState`, already supplied
  with `with_state`.
- **"The error is where the compiler points."** With inferred types, the error
  is where the inferred type and the real one collide. The `State<Config>`
  example reports a mismatch at `with_state`, but the cause is a missing
  `FromRef` impl.

## Summary

- Axum's extractors come in two kinds: `FromRequestParts` borrows the request's
  parts, `FromRequest` consumes the whole request. In a handler, every argument
  but the last must be a parts extractor; the last may be either.
- A blanket impl makes every parts extractor a `FromRequest`. The marker
  parameter `M` (`ViaParts` for that impl, `ViaRequest` by default) keeps it
  from overlapping the body extractors, which coherence would otherwise reject
  because other crates could make any type a parts extractor for their own
  state.
- The per-arity impl splits the arguments into an initial segment and a last
  element, bounded by the two traits. Its tag is `(M, T1, ..., Tn)`; arity zero
  uses `((),)`, and plain values are handlers with the tag
  `IntoResponseHandler`.
- Custom extractors implement one of the traits, for every state type or for
  one. `Option<T>` requires an opt-in in axum 0.8; `Result<T, T::Rejection>`
  hands the rejection to the handler. `IntoResponse` overloads what a handler
  may return.
- `State<T>` works when `T: FromRef<S>`. The state type `S` is inferred, and a
  unique candidate can fix it earlier than you expect.
- The router erases in two steps: `get` turns the handler into a value with a
  function pointer that knows the tag, and `with_state` binds the state. The tag
  lives on only in `HandlerService`'s `PhantomData<fn() -> T>`, which is why
  `get` requires `T: 'static`.
- Errors about handlers read "`F: Handler<_, _>` is not satisfied". The note
  comes from `#[diagnostic::on_unimplemented]`; `#[diagnostic::do_not_recommend]`
  keeps the compiler from explaining through the impls, for better and worse;
  `#[debug_handler]` checks one argument at a time.

## Exercises

1. Write a body extractor `Lines` that yields the non-empty lines of the body,
   and use it as the last argument of a handler that also takes the `Method`.
   *Hint:* implement `FromRequest<S>` (the marker defaults to `ViaRequest`) for
   every `S: Send + Sync`, with `type Rejection = Infallible`.
2. Predict the tags of these handlers in a router whose state is `AppState`,
   then check: `f(Method, Path<u32>)`, `g(Path<u32>, String)`,
   `h(State<AppState>)`, and the value `"hi"`.
   *Hint:* the marker depends only on the last argument; a value handler has a
   marker of its own.
3. Write an extractor `Token` for an `Authorization: Bearer <token>` header that
   can be used as `Option<Token>`: a missing header is `None`, a header that does
   not start with `Bearer ` is rejected with status 400.
   *Hint:* implement `OptionalFromRequestParts`, not `FromRequestParts`; its
   method returns `Result<Option<Self>, Self::Rejection>`.
4. `Length` from the ambiguity example is both kinds of extractor. Does
   `async fn path_length(Length(n): Length, body: String)` compile as a handler?
   Predict, then check, and explain.
   *Hint:* which trait must an argument implement when it is not last?
5. `Router::with_state` returns `Router<S2>` for any `S2`. Write down the type
   of every intermediate value in
   `Router::new().route("/", get(greet)).with_state(state)` for the `greet` of
   `ch08_erasure_steps.rs`, and say where each of `H`, `T` and `S` was last
   mentioned.
   *Hint:* the output of `ch08_erasure_steps.rs` shows most of them; the rest is
   in the erasure diagram.
6. Make the `Template` closure of `ch08_not_clone.rs` a valid handler without
   changing `Template`.
   *Hint:* the closure must be `Clone`, and it is `Clone` when everything it
   captures is.
