# Chapter 8 · Inside Axum: Extractors, Markers and the Router

Here is a small web service that keeps notes. It has a health check, a route
that lists the notes or adds one, and a route that shows one note by number:

```rust
async fn health() -> &'static str {
    "ok"
}

async fn list(State(state): State<AppState>) -> String {
    let notes = state.notes.lock().unwrap();
    let lines: Vec<String> = notes
        .iter()
        .enumerate()
        .map(|(i, n)| format!("{}. {n}", i + 1))
        .collect();
    if lines.is_empty() {
        "no notes".to_string()
    } else {
        lines.join(" | ")
    }
}

async fn show(
    State(state): State<AppState>,
    Path(id): Path<usize>,
) -> Result<String, (StatusCode, String)> {
    let notes = state.notes.lock().unwrap();
    match id.checked_sub(1).and_then(|i| notes.get(i)) {
        Some(note) => Ok(note.clone()),
        None => Err((StatusCode::NOT_FOUND, format!("no note {id}"))),
    }
}

async fn create(State(state): State<AppState>, body: String) -> (StatusCode, String) {
    let mut notes = state.notes.lock().unwrap();
    notes.push(body);
    (StatusCode::CREATED, format!("note {}", notes.len()))
}
```

```rust
let app = Router::new()
    .route("/health", get(health))
    .route("/notes", get(list).post(create))
    .route("/notes/{id}", get(show))
    .with_state(AppState::default());
```

If you have used axum, this is axum: `Router::new().route(..)`, `get(list)`,
`.post(create)`, extractors such as `State` and `Path` destructured in the
parameter list, handlers that return a string, a status and a string, or a
`Result`. It is in fact mini-axum, the library in `code/crates/mini-axum`, which
reproduces axum's handler machinery with the same traits and the same type
parameters, and nothing else. Sending it a few requests
(`code/examples/ch08_notes_service.rs`):

```rust
let requests = [
    Request::get("/notes"),
    Request::post("/notes", "buy milk"),
    Request::post("/notes", "read chapter 8"),
    Request::get("/notes"),
    Request::get("/notes/2"),
    Request::get("/notes/9"),
    Request::get("/notes/two"),
    Request::new("DELETE", "/notes", ""),
    Request::get("/health"),
    Request::get("/nowhere"),
];
for req in requests {
    let line = format!("{} {}", req.parts.method, req.parts.path);
    println!("{line:<16} -> {}", app.handle(req));
}
```

```text
GET /notes       -> 200 no notes
POST /notes      -> 201 note 1
POST /notes      -> 201 note 2
GET /notes       -> 200 1. buy milk | 2. read chapter 8
GET /notes/2     -> 200 read chapter 8
GET /notes/9     -> 404 no note 9
GET /notes/two   -> 400 cannot parse path parameter `id`
DELETE /notes    -> 405 method not allowed
GET /health      -> 200 ok
GET /nowhere     -> 404 not found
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
/// An extractor that needs only the parts of the request. It may appear in any
/// position of a handler's arguments.
pub trait FromRequestParts<S>: Sized {
    /// What the handler returns instead of running when extraction fails.
    type Rejection: IntoResponse;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}

/// An extractor that consumes the whole request, body included. It may appear
/// only as the last argument of a handler.
pub trait FromRequest<S, M = ViaRequest>: Sized {
    type Rejection: IntoResponse;

    fn from_request(
        req: Request,
        state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}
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
/// The request method: `GET`, `POST`, ...
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Method(pub String);

impl<S: Send + Sync> FromRequestParts<S> for Method {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Method(parts.method.clone()))
    }
}
```

and two body extractors: the body as a `String`, and the body parsed with
`FromStr`:

```rust
/// The body as text. It consumes the request, so it can only come last.
impl<S: Send + Sync> FromRequest<S> for String {
    type Rejection = Infallible;

    async fn from_request(req: Request, _: &S) -> Result<String, Infallible> {
        Ok(req.body)
    }
}

/// The body, parsed with `FromStr`: `Parsed<i64>` for a body `"42"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed<T>(pub T);

impl<S, T> FromRequest<S> for Parsed<T>
where
    S: Send + Sync,
    T: FromStr + Send,
{
    type Rejection = Rejection;

    async fn from_request(req: Request, _: &S) -> Result<Self, Rejection> {
        let body = req.body;
        body.trim().parse().map(Parsed).map_err(|_| {
            Rejection::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("cannot parse {body:?}"),
            )
        })
    }
}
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
/// Every parts extractor is also a whole-request extractor, so that it can be
/// used last. The marker `ViaParts` keeps this blanket impl apart from the
/// body extractors, which implement `FromRequest<S, ViaRequest>`.
impl<S, T> FromRequest<S, ViaParts> for T
where
    S: Send + Sync,
    T: FromRequestParts<S>,
{
    type Rejection = <T as FromRequestParts<S>>::Rejection;

    async fn from_request(req: Request, state: &S) -> Result<T, Self::Rejection> {
        let (mut parts, _body) = req.into_parts();
        T::from_request_parts(&mut parts, state).await
    }
}
```

It splits the request, throws away the body, and asks the parts extractor. The
impl is not for `FromRequest<S>` but for `FromRequest<S, ViaParts>`. Look again
at the trait: it has a second type parameter, `M`, with a default,
`M = ViaRequest`. So `impl FromRequest<S> for String` above is really
`impl FromRequest<S, ViaRequest> for String`, and the blanket impl is the only
impl with `ViaParts`. The two markers are empty enums, types with no values at
all, because they exist only to be type arguments:

```rust
/// Marker: this `FromRequest` impl comes from a `FromRequestParts` impl.
#[derive(Debug, Clone, Copy)]
pub enum ViaParts {}

/// Marker: this `FromRequest` impl is a genuine body extractor.
#[derive(Debug, Clone, Copy)]
pub enum ViaRequest {}
```

These are the same in axum-core 0.5.6 (`src/extract/mod.rs`), except that
there they live in a private module, so that users cannot name them.

### Why the marker?

What would happen without `M`? Here is the same pair of impls, with a
single-parameter `FromRequest` (a self-contained program,
`code/compile_fail/ch08_no_marker_overlap.rs`):

```rust
pub trait FromRequest<S>: Sized {
    fn from_request(req: Request, state: &S) -> Option<Self>;
}

/// Every parts extractor can also come last.
impl<S, T: FromRequestParts<S>> FromRequest<S> for T {
    fn from_request(_req: Request, state: &S) -> Option<T> {
        T::from_request_parts(&mut Parts, state)
    }
}

/// The body as a string.
impl<S> FromRequest<S> for String {
    fn from_request(req: Request, _: &S) -> Option<String> {
        Some(req.body)
    }
}
```

Before you read the diagnostic, remember Chapter 7's step 3: two impls whose
heads could unify were accepted, because the compiler could prove that no tuple
implements `FromMessage`. Here the compiler would need to prove that `String` is
not a parts extractor. It is not, in this crate. Does it compile?

```text
error[E0119]: conflicting implementations of trait `FromRequest<_>` for type `String`
  --> compile_fail/ch08_no_marker_overlap.rs:27:1
   |
20 | impl<S, T: FromRequestParts<S>> FromRequest<S> for T {
   | ---------------------------------------------------- first implementation here
...
27 | impl<S> FromRequest<S> for String {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation for `String`
   |
   = note: downstream crates may implement trait `FromRequestParts<_>` for type `std::string::String`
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
/// One impl per arity: the arguments `T1 ... Tn-1` must be parts extractors and
/// the last one, `Tn`, any extractor. `M` records which kind the last one is.
macro_rules! impl_handler {
    ([$($ty:ident),*], $last:ident) => {
        #[diagnostic::do_not_recommend]
        #[allow(non_snake_case, unused_mut)]
        impl<F, Fut, S, Res, M, $($ty,)* $last> Handler<(M, $($ty,)* $last,), S> for F
        where
            F: FnOnce($($ty,)* $last,) -> Fut + Clone + Send + Sync + 'static,
            Fut: Future<Output = Res> + Send,
            S: Send + Sync + 'static,
            Res: IntoResponse,
            $( $ty: FromRequestParts<S> + Send, )*
            $last: FromRequest<S, M> + Send,
        {
            type Future = Pin<Box<dyn Future<Output = Response> + Send>>;

            fn call(self, req: Request, state: S) -> Self::Future {
                let (mut parts, body) = req.into_parts();
                Box::pin(async move {
                    $(
                        let $ty = match $ty::from_request_parts(&mut parts, &state).await {
                            Ok(value) => value,
                            Err(rejection) => return rejection.into_response(),
                        };
                    )*

                    let req = Request::from_parts(parts, body);

                    let $last = match $last::from_request(req, &state).await {
                        Ok(value) => value,
                        Err(rejection) => return rejection.into_response(),
                    };

                    self($($ty,)* $last,).await.into_response()
                })
            }
        }
    };
}

// impl_handler!([], T1); impl_handler!([T1], T2); ... impl_handler!([T1, .., T15], T16);
overload_macros::all_tuples_split!(impl_handler, 1, 16, T);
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

```rust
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
async fn hello() -> &'static str {
    "hello"
}

async fn method(Method(m): Method) -> String {
    m
}

async fn echo(Method(m): Method, body: String) -> String {
    format!("{m} {body}")
}

async fn both(Method(m): Method, Headers(h): Headers) -> String {
    format!("{m} with {} headers", h.len())
}

async fn item(Path(id): Path<u32>, body: String) -> String {
    format!("item {id}: {body}")
}
```

```rust
println!("hello    {}", tag_of::<_, (), _>(&hello));
println!("method   {}", tag_of::<_, (), _>(&method));
println!("echo     {}", tag_of::<_, (), _>(&echo));
println!("both     {}", tag_of::<_, (), _>(&both));
println!("item     {}", tag_of::<_, (), _>(&item));
println!("\"pong\"   {}", tag_of::<_, (), _>(&"pong"));
```

Predict the first five before you look; the sixth comes later.

```text
hello    ((),)
method   (ViaParts, Method)
echo     (ViaRequest, Method, String)
both     (ViaParts, Method, Headers)
item     (ViaRequest, Path<u32>, String)
"pong"   IntoResponseHandler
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
async fn echo(body: String, Method(method): Method) -> String {
    format!("{method} {body}")
}

pub fn app() -> Router {
    Router::new().route("/echo", post(echo))
}
```

```text
error[E0277]: the trait bound `fn(String, Method) -> impl Future<Output = String> {echo}: Handler<_, _>` is not satisfied
   --> compile_fail/ch08_body_not_last.rs:12:39
    |
 12 |     Router::new().route("/echo", post(echo))
    |                                  ---- ^^^^ the trait `Handler<_, _>` is not implemented for fn item `fn(String, Method) -> impl Future<Output = String> {echo}`
    |                                  |
    |                                  required by a bound introduced by this call
    |
    = note: every argument must be an extractor (`FromRequestParts`, and the last one may be `FromRequest`), the function must be `async` and return a type that implements `IntoResponse`, and it can take at most 16 arguments
note: required by a bound in `post`
   --> crates/mini-axum/src/routing.rs:200:8
    |
198 | pub fn post<H, T, S>(handler: H) -> MethodRouter<S>
199 | where
200 |     H: Handler<T, S>,
    |        ^^^^^^^^^^^^^ required by this bound in `post`
```

Read it from the top. The type in the message,
`fn(String, Method) -> impl Future<Output = String> {echo}`, is the type of the
function item `echo`: an `async fn` returns a future, which the compiler writes
as `impl Future<Output = String>`. `Handler<_, _>` is the bound it could not
prove; both the tag and the state are unknown, because no impl applied. The
`note` is not from the compiler: it is mini-axum's own text, attached to the
`Handler` trait with `#[diagnostic::on_unimplemented]`:

```rust
/// An async function (or closure) whose arguments are all extractors.
///
/// `T` is a *tag*: it is inferred from the function's signature and recorded in
/// no value. It exists only to keep the blanket impls below apart.
#[diagnostic::on_unimplemented(
    note = "every argument must be an extractor (`FromRequestParts`, and the last \
            one may be `FromRequest`), the function must be `async` and return a \
            type that implements `IntoResponse`, and it can take at most 16 arguments"
)]
pub trait Handler<T, S>: Clone + Send + Sync + Sized + 'static {
    /// The future returned by `call`.
    type Future: Future<Output = Response> + Send + 'static;

    /// Extract the arguments from the request and run the function.
    fn call(self, req: Request, state: S) -> Self::Future;

    /// Bind the state: the result no longer mentions `S` in its interface.
    fn with_state(self, state: S) -> HandlerService<Self, T, S> {
        HandlerService::new(self, state)
    }
}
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
async fn show(id: u32) -> String {
    format!("note {id}")
}

pub fn app() -> Router {
    Router::new().route("/notes/{id}", get(show))
}
```

```text
error[E0277]: the trait bound `fn(u32) -> impl Future<Output = String> {show}: Handler<_, _>` is not satisfied
   --> compile_fail/ch08_not_an_extractor.rs:11:44
    |
 11 |     Router::new().route("/notes/{id}", get(show))
    |                                        --- ^^^^ the trait `Handler<_, _>` is not implemented for fn item `fn(u32) -> impl Future<Output = String> {show}`
    |                                        |
    |                                        required by a bound introduced by this call
    |
    = note: every argument must be an extractor (`FromRequestParts`, and the last one may be `FromRequest`), the function must be `async` and return a type that implements `IntoResponse`, and it can take at most 16 arguments
note: required by a bound in `mini_axum::get`
   --> crates/mini-axum/src/routing.rs:189:8
    |
187 | pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
188 | where
189 |     H: Handler<T, S>,
    |        ^^^^^^^^^^^^^ required by this bound in `get`
```

And a handler with seventeen arguments, one more than the largest arity
(`code/compile_fail/ch08_too_many_arguments.rs`):

```text
error[E0277]: the trait bound `fn(Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method) -> _ {seventeen}: Handler<_, _>` is not satisfied
   --> compile_fail/ch08_too_many_arguments.rs:30:34
    |
 30 |     Router::new().route("/", get(seventeen))
    |                              --- ^^^^^^^^^ unsatisfied trait bound
    |                              |
    |                              required by a bound introduced by this call
    |
    = help: the trait `Handler<_, _>` is not implemented for fn item `fn(Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method, Method) -> _ {seventeen}`
    = note: every argument must be an extractor (`FromRequestParts`, and the last one may be `FromRequest`), the function must be `async` and return a type that implements `IntoResponse`, and it can take at most 16 arguments
note: required by a bound in `mini_axum::get`
   --> crates/mini-axum/src/routing.rs:189:8
    |
187 | pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
188 | where
189 |     H: Handler<T, S>,
    |        ^^^^^^^^^^^^^ required by this bound in `get`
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
/// No arguments. The tag `((),)` is a one-element tuple, so it never unifies
/// with the tags `(M, T1, ...)` of the impls below, which have at least two.
#[diagnostic::do_not_recommend]
impl<F, Fut, Res, S> Handler<((),), S> for F
where
    F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Res> + Send,
    Res: IntoResponse,
{
    type Future = Pin<Box<dyn Future<Output = Response> + Send>>;

    fn call(self, _req: Request, _state: S) -> Self::Future {
        Box::pin(async move { self().await.into_response() })
    }
}
```

Any tag whose shape differs from the others would do; axum's choice is `((),)`,
and mini-axum copies it. `hello` in the program above got exactly that tag.

The third family is the surprising one: a handler does not have to be a
function. Any value that can be turned into a response, and cloned, is a
handler that ignores the request and returns a clone of itself:

```rust
/// Marker for the third family: a plain value that is already a response.
#[derive(Debug, Clone, Copy)]
pub enum IntoResponseHandler {}

/// `get("pong")`: a handler that ignores the request and returns a clone of a
/// value.
#[diagnostic::do_not_recommend]
impl<T, S> Handler<IntoResponseHandler, S> for T
where
    T: IntoResponse + Clone + Send + Sync + 'static,
{
    type Future = Ready<Response>;

    fn call(self, _req: Request, _state: S) -> Self::Future {
        ready(self.into_response())
    }
}
```

Its tag is a marker type of its own, `IntoResponseHandler`, an empty enum that
no tuple can unify with. Axum 0.8.9 has the same impl, with the marker in a
private module (`src/handler/mod.rs`). The last line of the tags above shows it,
and so do the routes below:

```rust
let app = Router::new()
    .route("/ping", get("pong"))
    .route("/teapot", get((StatusCode(418), "short and stout")))
    .route("/echo", post(echo));
for req in [
    Request::get("/ping"),
    Request::get("/teapot"),
    Request::post("/echo", "hi"),
] {
    println!("{}", app.handle(req));
}
```

```text
200 pong
418 short and stout
200 POST hi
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
/// The `User-Agent` header. Works with any state type.
struct UserAgent(String);

impl<S: Send + Sync> FromRequestParts<S> for UserAgent {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        match parts.header("user-agent") {
            Some(agent) => Ok(UserAgent(agent.to_string())),
            None => Err((StatusCode::BAD_REQUEST, "missing user agent")),
        }
    }
}
```

The bound `S: Send + Sync` is not decoration, at least not its `Sync` half. The
`async fn` returns a future that holds `&S` while it runs, and the trait
requires that future to be `Send`; a `&S` is `Send` only when `S` is `Sync`.
`Send` is not needed here, but axum's own extractors carry the same pair of
bounds, and `get` and the router require both of the state anyway.

The second extractor checks an API key against the application state, so it
needs a particular state type, and implements the trait for that type only:

```rust
/// Proof that the request carried the right API key. It holds no data, and
/// it needs a specific state type, so it implements the trait for that type
/// only.
struct ApiKey;

impl FromRequestParts<AppState> for ApiKey {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        match parts.header("x-api-key") {
            Some(key) if key == state.api_key => Ok(ApiKey),
            Some(_) => Err((StatusCode::UNAUTHORIZED, "wrong API key")),
            None => Err((StatusCode::UNAUTHORIZED, "missing API key")),
        }
    }
}
```

`ApiKey` carries no data. Like the `Admin` guard of Chapter 7, its existence in
a handler's argument list is the check:

```rust
async fn publish(_: ApiKey, UserAgent(agent): UserAgent, body: String) -> String {
    format!("published {body:?} from {agent}")
}
```

```rust
let requests = [
    Request::post("/publish", "hello")
        .header("x-api-key", "s3cret")
        .header("user-agent", "curl"),
    Request::post("/publish", "hello").header("x-api-key", "s3cret"),
    Request::post("/publish", "hello").header("x-api-key", "guess"),
    Request::post("/publish", "hello").header("user-agent", "curl"),
];
for req in requests {
    println!("{}", app.handle(req));
}
```

What do the four requests return? The second has the right key but no user
agent; the fourth has a user agent but no key.

```text
200 published "hello" from curl
400 missing user agent
401 wrong API key
401 missing API key
```

Extraction runs left to right and stops at the first rejection, so the fourth
request is turned away by `ApiKey` before `UserAgent` is even asked. If you
want a particular check to run first, put its extractor first.

### Optional extraction: `Option<T>`

Some inputs are optional: a page number in the query string, for instance. In
axum 0.7 the answer was simple and dangerous: `Option<T>` was an extractor for
*every* extractor `T`, and it turned any rejection into `None`. From
axum-core 0.4.5 (the version axum 0.7.9 uses), `src/extract/mod.rs`:

```rust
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
/// An extractor that can be used as `Option<Self>`. As in axum 0.8, `Option<T>`
/// is an extractor only for the types that opt in, and `None` means "absent",
/// not "failed": a value that is present but malformed is still rejected.
pub trait OptionalFromRequestParts<S>: Sized {
    type Rejection: IntoResponse;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Option<Self>, Self::Rejection>> + Send;
}

impl<S, T> FromRequestParts<S> for Option<T>
where
    S: Send + Sync,
    T: OptionalFromRequestParts<S>,
{
    type Rejection = T::Rejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Option<T>, Self::Rejection> {
        T::from_request_parts(parts, state).await
    }
}

/// A missing query string gives `None`; a malformed one is rejected.
impl<S, T> OptionalFromRequestParts<S> for Query<T>
where
    S: Send + Sync,
    T: FromPairs + Send,
{
    type Rejection = Rejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Option<Self>, Rejection> {
        if parts.query.is_empty() {
            return Ok(None);
        }
        <Query<T> as FromRequestParts<S>>::from_request_parts(parts, state)
            .await
            .map(Some)
    }
}
```

In use (`code/examples/ch08_optional_and_result.rs`):

```rust
/// `?page=N`
struct Paging {
    page: u32,
}

impl FromPairs for Paging {
    fn from_pairs(pairs: &[(String, String)]) -> Result<Self, String> {
        let (_, page) = pairs.iter().find(|(k, _)| k == "page").ok_or("no page")?;
        let page = page
            .parse()
            .map_err(|_| format!("{page:?} is not a page"))?;
        Ok(Paging { page })
    }
}

async fn items(paging: Option<Query<Paging>>) -> String {
    match paging {
        Some(Query(p)) => format!("items, page {}", p.page),
        None => "items, first page".to_string(),
    }
}
```

```text
GET /items           -> 200 items, first page
GET /items?page=2    -> 200 items, page 2
GET /items?page=two  -> 400 bad query: "two" is not a page
```

Absent gives `None`, present gives `Some`, malformed is rejected. What about an
extractor that did not opt in? `Method` has no `OptionalFromRequestParts` impl
(`code/compile_fail/ch08_option_not_opted_in.rs`):

```rust
async fn method(method: Option<Method>) -> String {
    match method {
        Some(Method(m)) => m,
        None => "no method?".to_string(),
    }
}

pub fn app() -> Router {
    Router::new().route("/", get(method))
}
```

```text
error[E0277]: the trait bound `fn(Option<Method>) -> impl Future<Output = String> {method}: Handler<_, _>` is not satisfied
   --> compile_fail/ch08_option_not_opted_in.rs:15:34
    |
 15 |     Router::new().route("/", get(method))
    |                              --- ^^^^^^ the trait `Handler<_, _>` is not implemented for fn item `fn(Option<Method>) -> impl Future<Output = String> {method}`
    |                              |
    |                              required by a bound introduced by this call
    |
    = note: every argument must be an extractor (`FromRequestParts`, and the last one may be `FromRequest`), the function must be `async` and return a type that implements `IntoResponse`, and it can take at most 16 arguments
note: required by a bound in `mini_axum::get`
   --> crates/mini-axum/src/routing.rs:189:8
    |
187 | pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
188 | where
189 |     H: Handler<T, S>,
    |        ^^^^^^^^^^^^^ required by this bound in `get`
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
/// `Result<T, T::Rejection>`: the handler runs either way and sees the
/// rejection instead of returning it.
impl<S, T> FromRequestParts<S> for Result<T, T::Rejection>
where
    S: Send + Sync,
    T: FromRequestParts<S>,
{
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Self, Infallible> {
        Ok(T::from_request_parts(parts, state).await)
    }
}
```

```rust
async fn agent(agent: Result<UserAgent, (StatusCode, &'static str)>) -> String {
    match agent {
        Ok(UserAgent(name)) => format!("hello, {name}"),
        Err((_, why)) => format!("hello, stranger ({why})"),
    }
}
```

```text
GET /agent           -> 200 hello, curl
GET /agent           -> 200 hello, stranger (missing user agent)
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
/// Anything a handler may return.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be turned into a response",
    note = "a handler must return a type that implements `IntoResponse`"
)]
pub trait IntoResponse {
    fn into_response(self) -> Response;
}

impl IntoResponse for Response {
    fn into_response(self) -> Response {
        self
    }
}

impl IntoResponse for &'static str {
    fn into_response(self) -> Response {
        Response::new(StatusCode::OK, self)
    }
}

impl IntoResponse for String {
    fn into_response(self) -> Response {
        Response::new(StatusCode::OK, self)
    }
}

impl IntoResponse for () {
    fn into_response(self) -> Response {
        Response::new(StatusCode::NO_CONTENT, "")
    }
}

impl IntoResponse for StatusCode {
    fn into_response(self) -> Response {
        Response::new(self, "")
    }
}

/// A status and a body: `(StatusCode::CREATED, "made")`.
impl<R: IntoResponse> IntoResponse for (StatusCode, R) {
    fn into_response(self) -> Response {
        let (status, body) = self;
        Response {
            status,
            ..body.into_response()
        }
    }
}

/// `Ok` and `Err` can be different response types.
impl<T: IntoResponse, E: IntoResponse> IntoResponse for Result<T, E> {
    fn into_response(self) -> Response {
        match self {
            Ok(t) => t.into_response(),
            Err(e) => e.into_response(),
        }
    }
}
```

This is overloading on what a function returns, seen from the other side.
Chapter 3's `parse` and `collect` let the *caller* choose the return type, and
the trait builds it. Here the *handler* chooses, and the trait converts it into
the one type the framework needs. The impls compose: `(StatusCode, R)` works for
any `R` that is itself a response, and `Result<T, E>` for any two response types
(`code/examples/ch08_into_response.rs`):

```rust
async fn text() -> &'static str {
    "a static string"
}

async fn owned() -> String {
    format!("{} + {} = {}", 2, 2, 2 + 2)
}

async fn nothing() {}

async fn status() -> StatusCode {
    StatusCode::UNAUTHORIZED
}

async fn created() -> (StatusCode, String) {
    (StatusCode::CREATED, "made it".to_string())
}

async fn maybe() -> Result<&'static str, (StatusCode, &'static str)> {
    Err((StatusCode::BAD_REQUEST, "not today"))
}

async fn manual() -> Response {
    let mut response = Response::new(StatusCode::OK, "built by hand");
    response
        .headers
        .push(("x-handmade".to_string(), "yes".to_string()));
    response
}
```

```text
/text     -> 200 a static string []
/owned    -> 200 2 + 2 = 4 []
/nothing  -> 204 []
/status   -> 401 []
/created  -> 201 made it []
/maybe    -> 400 not today []
/manual   -> 200 built by hand [("x-handmade", "yes")]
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
/// The application state, or a part of it: `State<T>` works in a handler of a
/// router with state `S` whenever `T: FromRef<S>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct State<T>(pub T);

/// Get a `T` from a reference to an `S`. Implement it to let handlers extract
/// one field of the state instead of all of it.
pub trait FromRef<S> {
    fn from_ref(input: &S) -> Self;
}

/// The whole state.
impl<T: Clone> FromRef<T> for T {
    fn from_ref(input: &T) -> T {
        input.clone()
    }
}

impl<S, T> FromRequestParts<S> for State<T>
where
    S: Send + Sync,
    T: FromRef<S>,
{
    type Rejection = Infallible;

    async fn from_request_parts(_: &mut Parts, state: &S) -> Result<Self, Infallible> {
        Ok(State(T::from_ref(state)))
    }
}
```

`State<T>` works in a router with state `S` whenever `T: FromRef<S>`. The
blanket impl makes the whole state available (when it is `Clone`), and an
application adds impls for the parts it wants to hand out separately
(`code/examples/ch08_from_ref.rs`):

```rust
#[derive(Clone)]
struct AppState {
    db: Db,
    config: Config,
}

#[derive(Clone)]
struct Db {
    users: Vec<&'static str>,
}

#[derive(Clone)]
struct Config {
    motd: &'static str,
}

impl FromRef<AppState> for Db {
    fn from_ref(state: &AppState) -> Db {
        state.db.clone()
    }
}

impl FromRef<AppState> for Config {
    fn from_ref(state: &AppState) -> Config {
        state.config.clone()
    }
}
```

```rust
async fn users(State(db): State<Db>) -> String {
    db.users.join(", ")
}

async fn motd(State(config): State<Config>) -> &'static str {
    config.motd
}

async fn everything(State(state): State<AppState>) -> String {
    format!("{} users; {}", state.db.users.len(), state.config.motd)
}
```

```text
/users  -> 200 ada, bob
/motd   -> 200 hi!
/       -> 200 2 users; hi!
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
#[derive(Clone)]
pub struct AppState {
    pub config: Config,
}

#[derive(Clone)]
pub struct Config {
    pub motd: &'static str,
}

async fn motd(State(config): State<Config>) -> &'static str {
    config.motd
}

pub fn app(state: AppState) -> Router {
    Router::new().route("/motd", get(motd)).with_state(state)
}
```

You would expect an error about `FromRef`. Instead:

```text
error[E0308]: mismatched types
   --> compile_fail/ch08_state_inferred.rs:22:56
    |
 22 |     Router::new().route("/motd", get(motd)).with_state(state)
    |                                             ---------- ^^^^^ expected `Config`, found `AppState`
    |                                             |
    |                                             arguments to this method are incorrect
    |
note: method defined here
   --> crates/mini-axum/src/routing.rs:251:12
    |
234 | impl<S> Router<S>
...
251 |     pub fn with_state<S2>(self, state: S) -> Router<S2> {
    |            ^^^^^^^^^^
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
error[E0277]: the trait bound `fn(State<Config>) -> impl Future<Output = &'static str> {motd}: Handler<_, AppState>` is not satisfied
   --> compile_fail/ch08_state_without_from_ref.rs:23:31
    |
 23 |         .route("/motd", get::<_, _, AppState>(motd))
    |                               ^ the trait `Handler<_, AppState>` is not implemented for fn item `fn(State<Config>) -> impl Future<Output = &'static str> {motd}`
    |
    = note: every argument must be an extractor (`FromRequestParts`, and the last one may be `FromRequest`), the function must be `async` and return a type that implements `IntoResponse`, and it can take at most 16 arguments
note: required by a bound in `mini_axum::get`
   --> crates/mini-axum/src/routing.rs:189:8
    |
187 | pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
188 | where
189 |     H: Handler<T, S>,
    |        ^^^^^^^^^^^^^ required by this bound in `get`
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
/// A handler whose tag is gone but which still needs a state `S`.
pub struct BoxedIntoRoute<S>(Box<dyn ErasedIntoRoute<S>>);

/// The object-safe interface of a handler waiting for its state.
trait ErasedIntoRoute<S>: Send + Sync {
    fn clone_box(&self) -> Box<dyn ErasedIntoRoute<S>>;
    fn into_route(self: Box<Self>, state: S) -> Route;
}

/// The handler, and a function pointer that knows how to finish the job. The
/// pointer is created in `from_handler`, where `H: Handler<T, S>` is known; it
/// is the only place where `T` is still needed, and after that no type in the
/// router mentions `T`.
struct MakeErasedHandler<H, S> {
    handler: H,
    into_route: fn(H, S) -> Route,
}

impl<S> BoxedIntoRoute<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn from_handler<H, T>(handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        BoxedIntoRoute(Box::new(MakeErasedHandler {
            handler,
            into_route: |handler, state| {
                Route::new(Handler::with_state(handler, state))
            },
        }))
    }

    pub fn into_route(self, state: S) -> Route {
        self.0.into_route(state)
    }
}

impl<H, S> ErasedIntoRoute<S> for MakeErasedHandler<H, S>
where
    H: Clone + Send + Sync + 'static,
    S: 'static,
{
    fn clone_box(&self) -> Box<dyn ErasedIntoRoute<S>> {
        Box::new(MakeErasedHandler {
            handler: self.handler.clone(),
            into_route: self.into_route,
        })
    }

    fn into_route(self: Box<Self>, state: S) -> Route {
        (self.into_route)(self.handler, state)
    }
}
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

```rust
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
/// The handlers of one path, by method.
pub struct MethodRouter<S = ()> {
    endpoints: Vec<(String, Endpoint<S>)>,
}

enum Endpoint<S> {
    /// Waiting for the state.
    Handler(BoxedIntoRoute<S>),
    /// Ready to run.
    Route(Route),
}

impl<S> Clone for Endpoint<S> {
    fn clone(&self) -> Self {
        match self {
            Endpoint::Handler(h) => Endpoint::Handler(h.clone()),
            Endpoint::Route(r) => Endpoint::Route(r.clone()),
        }
    }
}

impl<S> MethodRouter<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        MethodRouter {
            endpoints: Vec::new(),
        }
    }

    /// Route requests with method `method` to `handler`.
    pub fn on<H, T>(mut self, method: &str, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        let endpoint = Endpoint::Handler(BoxedIntoRoute::from_handler(handler));
        self.endpoints.push((method.to_string(), endpoint));
        self
    }

    pub fn get<H: Handler<T, S>, T: 'static>(self, handler: H) -> Self {
        self.on("GET", handler)
    }

    pub fn post<H: Handler<T, S>, T: 'static>(self, handler: H) -> Self {
        self.on("POST", handler)
    }

    pub fn put<H: Handler<T, S>, T: 'static>(self, handler: H) -> Self {
        self.on("PUT", handler)
    }

    pub fn delete<H: Handler<T, S>, T: 'static>(self, handler: H) -> Self {
        self.on("DELETE", handler)
    }

    /// Bind the state of every handler, for any new state type `S2`.
    fn with_state<S2>(self, state: S) -> MethodRouter<S2> {
        let endpoints = self
            .endpoints
            .into_iter()
            .map(|(method, endpoint)| {
                let route = match endpoint {
                    Endpoint::Handler(h) => h.into_route(state.clone()),
                    Endpoint::Route(r) => r,
                };
                (method, Endpoint::Route(route))
            })
            .collect();
        MethodRouter { endpoints }
    }
}

impl<S: Clone + Send + Sync + 'static> Default for MethodRouter<S> {
    fn default() -> Self {
        MethodRouter::new()
    }
}

/// `get(handler)`: a method router with one handler for `GET`.
pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    MethodRouter::new().on("GET", handler)
}
```

```rust
/// Paths and their method routers. `S` is the state the handlers still need;
/// `Router<()>` needs none and can serve requests.
pub struct Router<S = ()> {
    routes: Vec<(String, MethodRouter<S>)>,
}

impl<S> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        Router { routes: Vec::new() }
    }

    /// Add a route. A pattern is a path whose segments may be `{name}`
    /// placeholders: `/users/{id}`.
    pub fn route(mut self, pattern: &str, methods: MethodRouter<S>) -> Self {
        self.routes.push((pattern.to_string(), methods));
        self
    }

    /// Provide the state. The result can have any state type `S2`; it is
    /// usually inferred as `()`, the router that serves requests.
    pub fn with_state<S2>(self, state: S) -> Router<S2> {
        let routes = self
            .routes
            .into_iter()
            .map(|(pattern, methods)| (pattern, methods.with_state(state.clone())))
            .collect();
        Router { routes }
    }
}
```

`with_state` walks over every endpoint and calls its function pointer with a
clone of the state. The function behind the pointer first calls
`Handler::with_state`, which pairs the handler with the state:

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
/// A handler whose tag and state are gone: a cloneable function from a request
/// to a future response.
#[derive(Clone)]
pub struct Route(Arc<dyn Fn(Request) -> BoxFuture<Response> + Send + Sync>);

impl Route {
    pub fn new<H, T, S>(service: HandlerService<H, T, S>) -> Route
    where
        H: Handler<T, S>,
        T: 'static,
        S: Clone + Send + Sync + 'static,
    {
        Route(Arc::new(move |req| Box::pin(service.call(req))))
    }

    pub fn call(&self, req: Request) -> BoxFuture<Response> {
        (self.0)(req)
    }
}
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
impl Router<()> {
    /// Find the route for a request and run its handler.
    pub async fn oneshot(&self, mut req: Request) -> Response {
        // The first route whose pattern matches decides, whatever the method.
        let matched = self.routes.iter().find_map(|(pattern, methods)| {
            Some((methods, match_path(pattern, &req.parts.path)?))
        });
        let Some((methods, params)) = matched else {
            return Response::new(StatusCode::NOT_FOUND, "not found");
        };
        req.parts.path_params = params;
        let endpoint = methods
            .endpoints
            .iter()
            .find(|(m, _)| *m == req.parts.method);
        let Some((_, endpoint)) = endpoint else {
            return Response::new(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
        };
        let route = match endpoint {
            Endpoint::Route(r) => r.clone(),
            Endpoint::Handler(h) => h.clone().into_route(()),
        };
        route.call(req).await
    }

    /// `oneshot`, run to completion on the current thread.
    pub fn handle(&self, req: Request) -> Response {
        block_on(self.oneshot(req))
    }
}
```

### Watching the types shrink

The program `code/examples/ch08_erasure_steps.rs` takes these steps one at a
time and prints the type of the value after each, with module paths stripped:

```rust
// Two steps by hand: bind the state, then erase the handler.
let service = Handler::with_state(greet, state.clone());
show("handler", &greet);
show("Handler::with_state(..)", &service);
let route: Route = Route::new(service);
show("Route::new(..)", &route);
```

```rust
// The same steps, as the router takes them.
let methods: MethodRouter<AppState> = get(greet);
show("get(greet)", &methods);
let router: Router<AppState> = Router::new().route("/greet/{name}", methods);
show("Router::route(..)", &router);
let app: Router = router.with_state(state);
show("Router::with_state(..)", &app);
println!("{}", app.handle(Request::get("/greet/ada")));
```

```text
handler                    greet
Handler::with_state(..)    HandlerService<greet, (ViaParts, State<AppState>, Path<String>), AppState>
Route::new(..)             Route
get(greet)                 MethodRouter<AppState>
Router::route(..)          Router<AppState>
Router::with_state(..)     Router
200 hello, ada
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
/// The request's length: of the path, from the parts; of the body, from the
/// whole request.
pub struct Length(pub usize);

impl<S: Send + Sync> FromRequestParts<S> for Length {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Length(parts.path.len()))
    }
}

impl<S: Send + Sync> FromRequest<S> for Length {
    type Rejection = Infallible;

    async fn from_request(req: Request, _: &S) -> Result<Self, Infallible> {
        Ok(Length(req.body.len()))
    }
}
```

Both impls are fine, and they do not overlap: one is for `ViaRequest`, and the
blanket impl gives `ViaParts`. The trouble starts when `Length` is the *last*
argument of a handler:

```rust
async fn length(Length(n): Length) -> String {
    n.to_string()
}

pub fn app() -> Router {
    Router::new().route("/length", post(length))
}
```

```text
error[E0283]: type annotations needed
   --> compile_fail/ch08_ambiguous_marker.rs:36:36
    |
 36 |     Router::new().route("/length", post(length))
    |                                    ^^^^ ------ type must be known at this point
    |                                    |
    |                                    cannot infer type of the type parameter `T` declared on the function `post`
    |
note: multiple `impl`s satisfying `Length: FromRequest<(), _>` found
   --> compile_fail/ch08_ambiguous_marker.rs:21:1
    |
 21 | impl<S: Send + Sync> FromRequest<S> for Length {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: and another `impl` found in the `mini_axum` crate:
            - impl<S, T> FromRequest<S, ViaParts> for T
              where S: Send, S: Sync, T: FromRequestParts<S>;
    = note: required for `fn(Length) -> impl Future<Output = String> {length}` to implement `Handler<(_, Length), ()>`
note: required by a bound in `post`
   --> crates/mini-axum/src/routing.rs:200:8
    |
198 | pub fn post<H, T, S>(handler: H) -> MethodRouter<S>
199 | where
200 |     H: Handler<T, S>,
    |        ^^^^^^^^^^^^^ required by this bound in `post`
help: consider specifying the generic arguments
    |
 36 |     Router::new().route("/length", post::<_, (M, Length), ()>(length))
    |                                        ++++++++++++++++++++++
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
pub struct Template(String);

impl Template {
    fn render(&self) -> String {
        self.0.replace("{name}", "world")
    }
}

pub fn app() -> Router {
    let template = Template("hello, {name}".to_string());
    Router::new().route("/", get(move || async move { template.render() }))
}
```

```text
error[E0277]: the trait bound `{closure@compile_fail/ch08_not_clone.rs:17:34: 17:41}: Handler<((),), ()>` is not satisfied
   --> compile_fail/ch08_not_clone.rs:17:34
    |
 17 |     Router::new().route("/", get(move || async move { template.render() }))
    |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `Handler<((),), ()>` is not implemented for closure `{closure@compile_fail/ch08_not_clone.rs:17:34: 17:41}`
   --> compile_fail/ch08_not_clone.rs:17:34
    |
 17 |     Router::new().route("/", get(move || async move { template.render() }))
    |                                  ^^^^^^^
    = note: every argument must be an extractor (`FromRequestParts`, and the last one may be `FromRequest`), the function must be `async` and return a type that implements `IntoResponse`, and it can take at most 16 arguments
note: required by a bound in `mini_axum::get`
   --> crates/mini-axum/src/routing.rs:189:8
    |
187 | pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
188 | where
189 |     H: Handler<T, S>,
    |        ^^^^^^^^^^^^^ required by this bound in `get`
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
