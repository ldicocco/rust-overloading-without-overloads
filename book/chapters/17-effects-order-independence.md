# Chapter 17 · Effects, Order and Independence

Here are two mini-axum handlers that take the same two extractors, in a
different order (`code/examples/ch17_sequential_extraction.rs`):

```rust
async fn take_then_check(TakeToken(t): TakeToken, HasToken(h): HasToken) -> String {
    format!("token {t}, still there: {h}")
}

async fn check_then_take(HasToken(h): HasToken, TakeToken(t): TakeToken) -> String {
    format!("token {t}, still there: {h}")
}
```

`TakeToken` reads the `authorization` header, and `HasToken` says whether there
is one. Send both handlers the same request, with a token. Before you look at
the output below: do they return the same thing?

```text
/a token=true  -> 200 token secret, still there: false ran: TakeToken, HasToken
/b token=true  -> 200 token secret, still there: true  ran: HasToken, TakeToken
```

They do not. Swapping two arguments changed the result. A function signature
that lists its inputs looks like a set of independent requirements ("give me a
token, and tell me whether there is a token"), but in axum it is also a
*program*: the extractors run in the order of the arguments, each one can
change what the next one sees, and the first one that fails ends the call. This
chapter is about that hidden program. It compares axum's choice with Actix
Web's, where extractions are independent and can make progress at the same
time; it explains why the request body must come last; and it shows how Bevy
reads the same kind of signature to find out what each system touches, so that
it can decide which systems may run at the same time.

**In this chapter you will learn:**
- why the order of a handler's arguments is the order of their effects in axum,
  why the first rejection stops the rest, and how extractors can cooperate
- how Actix Web's extraction of a tuple of arguments differs: independent
  extractions, polled together
- the difference between "do this, then that, stop at the first failure" and
  "do these independently, then combine", and what each makes possible
- why the body must be extracted last, and how axum makes that a type rule while
  Actix Web checks it at run time
- how a Bevy system parameter has a static part, known before the system runs,
  and a dynamic part
- how a scheduler decides which systems may run at the same time, and why
  compatible systems give the same world in either order
- how Bevy lifts Rust's rule "many readers or one writer" from references to
  whole systems

## The order of the arguments is the order of the effects

Here are the two extractors in full. They implement `FromRequestParts` for a
state that carries a log, so that we can see which extractors ran:

```rust
/// The state carries a log, so that we can see which extractors ran.
#[derive(Clone, Default)]
struct AppState {
    log: Arc<Mutex<Vec<String>>>,
}

impl AppState {
    fn note(&self, line: &str) {
        self.log.lock().unwrap().push(line.to_string());
    }

    fn take_log(&self) -> String {
        std::mem::take(&mut *self.log.lock().unwrap()).join(", ")
    }
}
```

```rust
/// Takes the `authorization` header out of the request: later extractors no
/// longer see it.
struct TakeToken(String);

impl FromRequestParts<AppState> for TakeToken {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        state.note("TakeToken");
        let index = parts.headers.iter().position(|(k, _)| k == "authorization");
        match index {
            Some(i) => Ok(TakeToken(parts.headers.remove(i).1)),
            None => Err((StatusCode::UNAUTHORIZED, "no token")),
        }
    }
}

/// Only looks: is there an `authorization` header?
struct HasToken(bool);

impl FromRequestParts<AppState> for HasToken {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        state.note("HasToken");
        Ok(HasToken(parts.header("authorization").is_some()))
    }
}
```

`TakeToken` does not just read the header: it *removes* it from the parts, which
it can do because it receives `&mut Parts`. `HasToken` only looks. The program
sends four requests, two to each handler, with and without a token:

```rust
let state = AppState::default();
let app = Router::new()
    .route("/a", get(take_then_check))
    .route("/b", get(check_then_take))
    .with_state(state.clone());

for (path, token) in [("/a", true), ("/b", true), ("/a", false), ("/b", false)] {
    let mut req = Request::get(path);
    if token {
        req = req.header("authorization", "secret");
    }
    let response = app.handle(req).to_string();
    println!(
        "{path} token={token:<5} -> {response:<36} ran: {}",
        state.take_log()
    );
}
```

```text
/a token=true  -> 200 token secret, still there: false ran: TakeToken, HasToken
/b token=true  -> 200 token secret, still there: true  ran: HasToken, TakeToken
/a token=false -> 401 no token                         ran: TakeToken
/b token=false -> 401 no token                         ran: HasToken, TakeToken
```

Read the four lines one at a time.

1. `/a` with a token: `TakeToken` ran first and removed the header, so when
   `HasToken` looked, it was gone: "still there: false".
2. `/b` with a token: `HasToken` ran first and saw the header, then `TakeToken`
   removed it: "still there: true".
3. `/a` without a token: `TakeToken` rejected the request with 401, and the log
   shows that `HasToken` *never ran*.
4. `/b` without a token: `HasToken` ran (and found nothing), then `TakeToken`
   rejected the request.

All of this follows from the per-arity impl of `Handler` that Chapter 8 took
apart, in mini-axum and in axum 0.8.9 alike (`src/handler/mod.rs`). Inside the
future it returns, the extractors are awaited one after the other, every
parts extractor receives the same `&mut parts`, and each `match` returns the
rejection as the response as soon as an extractor fails. Three properties come
out of that code:

- **Order.** Extractors run in the order of the arguments, never at the same
  time. An extractor that waits (for a database, say) delays every extractor
  after it.
- **Dependence.** Through `&mut Parts`, an extractor can change what later
  extractors see. Usually that is an accident, as in our example; sometimes it is
  deliberate (an extractor that strips a prefix from the path, or caches a
  parsed value in the request for later extractors).
- **Short circuit.** The first failure ends the call. Later extractors do not
  run, and the client sees one rejection, even if three arguments were wrong.

### When dependence is the point

The token example made dependence look like a hazard. It is also a tool. Here an
extractor checks an API key and *leaves a note* for a later extractor: who the
caller is (`code/examples/ch17_cooperating_extractors.rs`):

```rust
/// Checks the API key and records who the caller is, for later extractors.
/// (Real axum would use `Parts::extensions`, a map from types to values; the
/// miniature has no extensions, so it uses a header.)
struct Authenticated;

impl<S: Send + Sync> FromRequestParts<S> for Authenticated {
    type Rejection = Rejection;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Rejection> {
        let user = match parts.header("x-api-key") {
            Some("key-ada") => "ada",
            Some("key-bob") => "bob",
            _ => return Err((StatusCode::UNAUTHORIZED, "bad key")),
        };
        parts
            .headers
            .push(("x-user-id".to_string(), user.to_string()));
        Ok(Authenticated)
    }
}

/// The caller, as recorded by `Authenticated`. It relies on running after it.
struct UserId(String);

impl<S: Send + Sync> FromRequestParts<S> for UserId {
    type Rejection = Rejection;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Rejection> {
        match parts.header("x-user-id") {
            Some(user) => Ok(UserId(user.to_string())),
            None => Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "UserId before Authenticated",
            )),
        }
    }
}
```

`UserId` does not repeat the authentication; it trusts that `Authenticated` ran
before it and left the user's id behind. Two handlers use the pair, in the two
possible orders:

```rust
async fn right_order(_: Authenticated, UserId(user): UserId) -> String {
    format!("hello, {user}")
}

async fn wrong_order(UserId(user): UserId, _: Authenticated) -> String {
    format!("hello, {user}")
}
```

```rust
let app = Router::new()
    .route("/right", get(right_order))
    .route("/wrong", get(wrong_order));
for (path, key) in [
    ("/right", "key-ada"),
    ("/right", "nope"),
    ("/wrong", "key-ada"),
] {
    let response = app.handle(Request::get(path).header("x-api-key", key));
    println!("{path:<7} {key:<8} -> {response}");
}
```

```text
/right  key-ada  -> 200 hello, ada
/right  nope     -> 401 bad key
/wrong  key-ada  -> 500 UserId before Authenticated
```

With the right order, authentication and identification cooperate, and a bad
key stops the call before `UserId` runs. With the wrong order, `UserId` runs
first, finds no note, and fails with a 500: a bug in the server, not in the
request. Both handlers compile; nothing in their types says that one of them is
wrong. Real axum offers the same kind of cooperation through
`Parts::extensions` (in the `http` crate, a map from types to values attached to
the request), where extractors and middleware can store values for each other.
It is a useful technique, and it turns the order of a handler's arguments into a
contract that only documentation and tests can enforce.

### A name for this kind of composition

"Do this, then that, where *that* may depend on what *this* did, and stop at the
first failure" is one of the most common ways to compose computations. You use
it every time you write a sequence of `?` in a function that returns a
`Result`: each line runs only if the previous ones succeeded, and it can use
their results. In functional programming, this kind of composition is what a
*monad* describes: a way of sequencing steps in which each step can depend on
the results and effects of the steps before it. You do not need the theory to
use the idea; what matters here is the consequence. Because each step *may*
depend on the previous ones, the steps must run in order, and a failure must
stop the steps after it: there is nothing sensible they could do without their
inputs.

That is a reasonable choice for a web framework, and axum makes it on purpose:
it is simple, it is predictable, and it gives extractors the power to cooperate
through the request. Its cost is that the argument list of a handler is
order-sensitive in a way that its type does not show.

## Joined extraction: Actix Web

Actix Web makes the opposite choice. The method of its extractor trait, in
actix-web 4.20.0 (`src/extract.rs`), is

```rust
fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future;
```

An extractor sees the request through a *shared* reference, so it cannot change
it for the extractors after it. (The payload, the body, is the exception; the
next section is about it.) And a handler's arguments are extracted as one
tuple, by an impl of `FromRequest` for tuples that the macro `tuple_from_req!`
generates. Its `from_request` calls `from_request` of every element, in order,
to create one future per argument; the future it returns then polls every
extraction that is not finished yet, each time it is polled. The heart of its
`poll` method, quoted verbatim from the macro (`$T` stands for each element
type):

```rust
let mut ready = true;
$(
    match this.$T.as_mut().project() {
        ExtractProj::Future { fut } => match fut.poll(cx) {
            Poll::Ready(Ok(output)) => {
                let _ = this.$T.as_mut().project_replace(ExtractFuture::Done { output });
            },
            Poll::Ready(Err(err)) => return Poll::Ready(Err(err.into())),
            Poll::Pending => ready = false,
        },
        ExtractProj::Done { .. } => {},
        ExtractProj::Empty => unreachable!("FromRequest polled after finished"),
    }
)+
```

An extraction that is still pending does not stop the others from being polled;
the tuple is ready when all are ready; the first error to appear is returned.

The difference is easiest to see with extractions that take time. The program
`code/examples/ch17_joined_extraction.rs` models an extraction as a future that
needs a few polls before it is ready, and logs every poll:

```rust
/// An extraction that needs `polls` more polls before it is ready, like one
/// that waits for a database or for the body to arrive.
struct Slow {
    name: &'static str,
    polls: u32,
    log: Log,
}

impl Future for Slow {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.polls == 0 {
            self.log.borrow_mut().push(format!("{} ready", self.name));
            return Poll::Ready(self.name);
        }
        self.polls -= 1;
        self.log.borrow_mut().push(format!("{} pending", self.name));
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}
```

A small join of two such futures, written in the style of `tuple_from_req!`,
polls each unfinished one on every poll:

```rust
/// Two extractions joined: each poll polls every extraction that is not done
/// yet, and the pair is ready when both are. Actix Web's `tuple_from_req!`
/// generates futures of this shape for tuples of extractors.
struct Join2<A: Future, B: Future> {
    a: A,
    b: B,
    a_out: Option<A::Output>,
    b_out: Option<B::Output>,
}

impl<A, B> Future for Join2<A, B>
where
    A: Future + Unpin,
    B: Future + Unpin,
    A::Output: Unpin,
    B::Output: Unpin,
{
    type Output = (A::Output, B::Output);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = &mut *self;
        if this.a_out.is_none()
            && let Poll::Ready(out) = Pin::new(&mut this.a).poll(cx)
        {
            this.a_out = Some(out);
        }
        if this.b_out.is_none()
            && let Poll::Ready(out) = Pin::new(&mut this.b).poll(cx)
        {
            this.b_out = Some(out);
        }
        match (this.a_out.take(), this.b_out.take()) {
            (Some(a), Some(b)) => Poll::Ready((a, b)),
            (a, b) => {
                (this.a_out, this.b_out) = (a, b);
                Poll::Pending
            }
        }
    }
}
```

The program extracts a slow `user` (two polls) and an immediate `body`, first
the axum way, with one `.await` after the other, then the Actix way, with the
join. Predict the two logs before you look.

```rust
let log: Log = Rc::default();

// axum: extract the first argument, then the second.
let (user, body) = extractions(&log);
let result = block_on(async { (user.await, body.await) });
println!("sequential {result:?}: {}", log.borrow().join(", "));

log.borrow_mut().clear();

// Actix Web: start both, poll whatever is not done yet.
let (user, body) = extractions(&log);
let result = block_on(Join2 {
    a: user,
    b: body,
    a_out: None,
    b_out: None,
});
println!("joined     {result:?}: {}", log.borrow().join(", "));
```

```text
sequential ("user", "body"): user pending, user pending, user ready, body ready
joined     ("user", "body"): user pending, body ready, user pending, user ready
```

Both produce the same pair, but the logs differ. Sequentially, `body` is not
even started until `user` is ready. Joined, `body` is ready on the first round,
while `user` is still pending; the join just keeps polling `user`. With real I/O
behind the extractions, the joined version waits for the slowest extraction, not
for the sum of all of them.

### Independent composition

"Start these independently, and combine their results when all are ready" is the
other common way to compose computations, and it has its own name in functional
programming: an *applicative functor*, from the paper "Applicative programming
with effects" by Conor McBride and Ross Paterson (Journal of Functional
Programming, 2008). Again the name matters less than the trade-off, which is
the mirror image of the sequential one:

- the steps cannot depend on each other (no extractor sees another's result or
  effect), which is a limitation;
- in exchange, they can run concurrently, and nothing about one can be decided
  by the others, so the whole computation can be inspected and combined freely.
  For example, since no step depends on another, there is no reason to stop at
  the first error: you can run all of them and report *every* error, which a
  sequence cannot do (Exercise 2 does it).

| | axum | Actix Web |
|---|---|---|
| extractor sees | `&mut Parts` (or the whole request, last) | `&HttpRequest`, `&mut Payload` |
| order of extraction | one after the other | all started, polled together |
| can see earlier extractors' effects | yes | no (except the payload) |
| on failure | stop at the first | the first error that appears |
| body extractor | last argument only (type rule) | any position (run-time rule) |

## The body is used at most once

Both frameworks agree on one thing: the body of a request is a stream that can
be read once. Rust has a word for values like that. A value that may be used at
most once is *affine*: you may move it once, or drop it without using it, but not
use it twice. (A value that must be used *exactly* once is called *linear*; Rust
has no general linear types, which is why dropping the body unread is fine.)
Every Rust value you can move is affine in this sense. What the frameworks need
is to lift that rule from *values* to *argument positions*: at most one argument
may consume the body.

### axum: a type rule

axum turns the rule into the shape of its traits. A parts extractor receives
`&mut Parts`, a borrow that leaves the request whole; a body extractor receives
the `Request` *by value* and consumes it. The per-arity impl gives the
`Request` to the last argument only, so a body extractor anywhere else is a type
error. Two body extractors (`code/compile_fail/ch17_two_bodies.rs`):

```rust
async fn both(first: String, second: String) -> String {
    format!("{first} {second}")
}

pub fn app() -> Router {
    Router::new().route("/", post(both))
}
```

```text
error[E0277]: the trait bound `fn(String, String) -> impl Future<Output = String> {both}: Handler<_, _>` is not satisfied
   --> compile_fail/ch17_two_bodies.rs:12:35
    |
 12 |     Router::new().route("/", post(both))
    |                              ---- ^^^^ the trait `Handler<_, _>` is not implemented for fn item `fn(String, String) -> impl Future<Output = String> {both}`
    |                              |
    |                              required by a bound introduced by this call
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

Chapter 8 read the same diagnostic in detail, for a `String` placed before a
`Method`. The point here is what it enforces:
the first `String` would have to be a `FromRequestParts`, and it is not,
because it needs the body. The affine discipline of the body is checked by the
compiler, with no run-time cost. The price is a rule users must learn ("the
body goes last"), and a diagnostic that does not state it directly.

### Actix Web: a run-time rule

Actix Web gives every extractor `&mut Payload`, so any of them may take the
body, in any position. The type system cannot tell which ones will. The rule is
enforced by the payload itself: in actix-http 3.22.1, `Payload::take` is
`mem::replace(self, Payload::None)`, so the first extractor that takes the
payload leaves `None` behind. The program `code/examples/ch17_affine_body.rs`
models it:

```rust
/// The request's body stream, as Actix Web hands it to extractors: through
/// `&mut`, so that the first body extractor can take it.
struct Payload(Option<String>);

impl Payload {
    /// Like `actix_http::Payload::take`: take the payload, leave nothing behind.
    fn take(&mut self) -> Option<String> {
        self.0.take()
    }
}

struct Headers(Vec<(String, String)>);

/// Actix-style extractors: shared access to the headers, `&mut` to the payload.
trait FromRequest: Sized {
    fn from_request(headers: &Headers, payload: &mut Payload) -> Self;
}

struct Body(String);

impl FromRequest for Body {
    fn from_request(_: &Headers, payload: &mut Payload) -> Body {
        Body(payload.take().unwrap_or_default())
    }
}

struct ContentType(String);

impl FromRequest for ContentType {
    fn from_request(headers: &Headers, _: &mut Payload) -> ContentType {
        let value = headers.0.iter().find(|(k, _)| k == "content-type");
        ContentType(value.map_or_default(|(_, v)| v.clone()))
    }
}
```

Arguments are extracted in order, with the same headers and the same payload:

```rust
/// Extract two arguments, in order, and call the handler.
fn call2<A: FromRequest, B: FromRequest, R>(
    handler: impl Fn(A, B) -> R,
    body: &str,
) -> R {
    let headers = Headers(vec![("content-type".into(), "text/plain".into())]);
    let mut payload = Payload(Some(body.to_string()));
    let a = A::from_request(&headers, &mut payload);
    let b = B::from_request(&headers, &mut payload);
    handler(a, b)
}
```

Now three handlers. Which of them see the body?

```rust
// One body extractor: fine, in either position.
let typed = call2(|ContentType(t), Body(b)| format!("{t}: {b:?}"), "hello");
let body_first = call2(|Body(b), ContentType(t)| format!("{t}: {b:?}"), "hello");
println!("{typed}");
println!("{body_first}");

// Two body extractors: the types allow it, and the second one gets nothing.
let twice = call2(
    |Body(a), Body(b)| format!("first {a:?}, second {b:?}"),
    "hello",
);
println!("{twice}");
```

```text
text/plain: "hello"
text/plain: "hello"
first "hello", second ""
```

One body extractor works in either position, which axum would not allow for the
second handler. Two body extractors compile, and the second one silently gets
nothing. Neither choice is wrong. axum catches a mistake at compile time and
pays with a positional rule; Actix Web allows more signatures and leaves the
mistake to run time (or to tests).

## What a Bevy system declares

Bevy's systems are also functions whose arguments are extracted from a context,
the world. But Bevy uses the signature for something axum and Actix Web do not
need: to decide which systems may run *at the same time*. That is possible
because a system parameter has two parts (Chapter 10): a *static* part,
`init_access`, which records what the parameter reads and writes and depends
only on its type; and a *dynamic* part, `get_param`, which produces the value
each time the system runs. The static part is available before anything runs.

Here are six systems whose bodies would panic if they ever ran
(`code/examples/ch17_static_analysis.rs`):

```rust
fn movement(_: Query<(&mut Position, &Velocity)>) {
    unreachable!("this example never runs a system")
}
fn gravity(_: Query<&mut Velocity>) {
    unreachable!()
}
fn tick(_: ResMut<Time>) {
    unreachable!()
}
fn scoring(_: ResMut<Score>, _: Res<Time>) {
    unreachable!()
}
fn render(_: Query<&Position>, _: Res<Score>) {
    unreachable!()
}
fn audit(_: Res<Time>, _: Res<Score>) {
    unreachable!()
}
```

The program adds them to a schedule and initializes it, which records every
system's accesses, and then asks the schedule which systems conflict and how
they can be grouped. Before you run it, work out by hand which pairs conflict:
a pair conflicts when one writes something the other reads or writes.

```rust
let mut world = World::new();
world.insert_resource(Time);
world.insert_resource(Score);

let mut schedule = Schedule::new();
schedule.add_systems((movement, gravity, tick, scoring, render, audit));
schedule.initialize(&mut world); // records accesses; runs nothing

println!("conflicts:");
for (a, b, data) in schedule.conflicts() {
    println!("  {a:<8} {b:<8} on {}", data.join(", "));
}
println!("batches:");
for (i, batch) in schedule.batches().iter().enumerate() {
    println!("  {i}: {}", batch.join(" | "));
}
```

```text
conflicts:
  movement gravity  on Velocity
  movement render   on Position
  tick     scoring  on Time
  tick     audit    on Time
  scoring  render   on Score
  scoring  audit    on Score
batches:
  0: movement
  1: gravity | tick
  2: scoring
  3: render | audit
```

No `unreachable!` fired: the analysis used the signatures only. `movement`
reads `Velocity`, which `gravity` writes; `render` reads `Position`, which
`movement` writes; `tick` writes `Time`, which `scoring` and `audit` read; and
`scoring` writes `Score`, which `render` and `audit` read. Every other pair is
compatible. The batches group systems, in order, into sets whose members are
pairwise compatible: `gravity` and `tick` touch different data, and `render`
and `audit` only read. The figure shows the conflicts and the batches.

![Six systems, the data they conflict on (the edges), and the batches the schedule forms. Systems in the same batch touch disjoint data or only read what they share, so they could run at the same time.](../images/ch17-independence.svg)

> [!IMPORTANT]
> Tuple dispatch lets a library see the *types* of a function's inputs. axum
> uses them to decide how to extract each argument; Bevy goes further and reads
> the signature as a declaration of what the function will touch. A plain Rust
> function becomes a description of its own resource usage, which a scheduler
> can analyze without running it.

Bevy 0.20.0 does the same with more machinery. Its `Access` type
(`src/query/access.rs`) keeps a set of `reads` (which, its comment notes, also
includes the writes) and a set of `writes`, and `Access::is_compatible` decides
compatibility in one line, quoted verbatim with its comment:

```rust
// We have a conflict if we write and they read or write, or if they
// write and we read or write.
self.writes.is_disjoint(&other.reads) && other.writes.is_disjoint(&self.reads)
```

### Where the two parts live

It is worth seeing exactly where the static and the dynamic parts are, in
mini-bevy's code. Here is the `SystemParam` impl of `Res<T>`, from
`code/crates/mini-bevy/src/param.rs`:

```rust
/// Shared access to the resource `T`.
pub struct Res<'w, T: 'static>(Ref<'w, T>);

impl<T: 'static> Deref for Res<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: 'static> SystemParam for Res<'_, T> {
    type State = ();
    type Item<'w, 's> = Res<'w, T>;

    fn init_state(_: &mut World) {}

    fn init_access(_: &(), access: &mut Access, world: &World) {
        let name = short_type_name::<T>();
        assert!(
            world.contains_resource::<T>(),
            "resource {name} does not exist"
        );
        access.add_resource_read::<T>();
    }

    fn get_param<'w, 's>(_: &'s mut (), world: &'w World) -> Res<'w, T> {
        Res(world.resource::<T>())
    }
}
```

`init_access` mentions no value of type `T` at all: it records "this system
reads `T`" using nothing but the type (and checks that the resource exists).
`get_param` is the dynamic part: it borrows the resource from the world, for
the lifetime `'w` of one run. And here is where a function system calls them,
in `code/crates/mini-bevy/src/system.rs`:

```rust
/// A function with the state and accesses of its parameters.
pub struct FunctionSystem<Marker, F: SystemParamFunction<Marker>> {
    func: F,
    name: String,
    state: Option<<F::Param as SystemParam>::State>,
    access: Access,
    // `fn() -> Marker`: the system owns no `Marker`, and the tag does not
    // affect whether the system is `Send`, `Sync` or covariant.
    _marker: PhantomData<fn() -> Marker>,
}

impl<Marker: 'static, F: SystemParamFunction<Marker>> System
    for FunctionSystem<Marker, F>
{
    type In = F::In;
    type Out = F::Out;

    fn name(&self) -> &str {
        &self.name
    }

    fn initialize(&mut self, world: &mut World) {
        let state = <F::Param as SystemParam>::init_state(world);
        self.access = Access::new(&self.name);
        <F::Param as SystemParam>::init_access(&state, &mut self.access, world);
        self.state = Some(state);
    }

    fn access(&self) -> &Access {
        &self.access
    }

    fn run(&mut self, input: F::In, world: &mut World) -> F::Out {
        let state = self.state.as_mut().expect("the system was not initialized");
        let param = <F::Param as SystemParam>::get_param(state, world);
        self.func.run(input, param)
    }
}
```

`initialize` runs once, when the schedule is initialized; it creates the state
and collects the accesses of *all* the parameters at once, because `F::Param`
is the tuple of the parameter types and the tuple impl of `SystemParam`
(Chapter 10) forwards `init_access` to every element. `run` runs every frame and
only calls `get_param`. The schedule reads `access()` in between, to compute
conflicts and batches, and that is all the analysis we saw needs: no system body
is involved, and the type `F::Param` that carries the information was obtained,
by the tuple-dispatch pattern, from nothing but the function's signature.

Computations whose shape is known before they run, so that a framework can
inspect, combine and schedule them, are a recurring theme in functional
programming (the *arrows* of John Hughes are one formulation). Bevy's system
parameters are a practical case: the static part is what the scheduler needs,
and the dynamic part is what the function needs, and the two travel together in
one type.

### Accesses compose

The accesses of a system are built from the accesses of its parameters. A tuple
of parameters (Chapter 10) records the union of its elements' accesses, but not
every union is allowed: `Res<Score>` and `ResMut<Score>` in the same system
would hand the function a shared and an exclusive borrow of the same data at the
same time. Mini-bevy panics when such a system is initialized (Chapter 10 shows
the message), before any data is touched. So combining accesses is a *partial*
operation: defined when the parts do not alias a mutable borrow, an error
otherwise.

Between two systems, the same test decides compatibility, and the table of
outcomes is one you already know:

| system A | system B | may run together? |
|---|---|---|
| reads `X` | reads `X` | yes |
| reads `X` | writes `X` | no |
| writes `X` | writes `X` | no |
| touches `X` | touches only `Y` | yes |

It is the borrow checker's rule, "any number of shared references or one
mutable reference", applied to whole systems: `Res` plays the part of `&`,
`ResMut` of `&mut`, and the scheduler checks the rule when the schedule is
built rather than when the code is compiled.

## Independent systems commute

Why is it safe to run compatible systems at the same time? Because their order
does not matter: whatever order you pick, the world ends up the same. The
program `code/examples/ch17_commuting_systems.rs` checks this with three small
systems:

```rust
fn advance_time(mut time: ResMut<Time>) {
    time.0 += 1;
}
fn double_score(mut score: ResMut<Score>) {
    score.0 *= 2;
}
fn add_bonus(mut score: ResMut<Score>) {
    score.0 += 10;
}
```

`both_orders` runs two systems in each order on two fresh worlds (time 0, score
5), and `verdict` asks the access sets whether the two are compatible:

```rust
/// Run `a` then `b` on one world and `b` then `a` on another, and compare.
fn both_orders<MA, MB>(
    a: impl IntoSystem<(), (), MA> + Copy,
    b: impl IntoSystem<(), (), MB> + Copy,
) -> (String, String) {
    let mut ab = new_world();
    ab.run_system_once(a);
    ab.run_system_once(b);
    let mut ba = new_world();
    ba.run_system_once(b);
    ba.run_system_once(a);
    (state(&ab), state(&ba))
}

/// What the access sets say about running `a` and `b` together.
fn verdict<MA, MB>(
    a: impl IntoSystem<(), (), MA>,
    b: impl IntoSystem<(), (), MB>,
) -> String {
    let mut schedule = Schedule::new();
    schedule.add_systems((a, b));
    schedule.initialize(&mut new_world());
    match schedule.conflicts().first() {
        None => "compatible".to_string(),
        Some((_, _, data)) => format!("conflict on {}", data.join(", ")),
    }
}
```

Predict the four worlds before you look:

```rust
let (ab, ba) = both_orders(advance_time, double_score);
println!(
    "advance_time, double_score: {}",
    verdict(advance_time, double_score)
);
println!("  one order:   {ab}");
println!("  other order: {ba}");

let (ab, ba) = both_orders(double_score, add_bonus);
println!(
    "double_score, add_bonus:    {}",
    verdict(double_score, add_bonus)
);
println!("  one order:   {ab}");
println!("  other order: {ba}");
```

```text
advance_time, double_score: compatible
  one order:   time 1, score 10
  other order: time 1, score 10
double_score, add_bonus:    conflict on Score
  one order:   time 0, score 20
  other order: time 0, score 30
```

`advance_time` and `double_score` touch different resources, so each sees
exactly what it would have seen alone, and both orders give the same world.
`double_score` and `add_bonus` both write `Score`, and the order changes the
result: (5 × 2) + 10 = 20, but (5 + 10) × 2 = 30. Systems that commute could
run in either order, or at the same time on two threads; systems that conflict
must be put in an order, and that order is part of the program's meaning.

The argument for why compatibility is enough fits in a paragraph. Suppose
system A and system B are compatible. Everything A reads, B does not write, so A
sees the same data whether B ran before it or not; therefore A computes the
same thing and makes the same writes in either order. The same holds for B.
And their writes go to different places, since neither writes what the other
writes. So after both have run, every piece of data holds what one of them
wrote, or what it held before, independently of the order. Notice what the
argument used: only *which* data each system reads and writes, which is exactly
what the access sets record. That is why the scheduler can rely on them without
looking at the code.

### From pairs to schedules

A schedule is a sequence of systems. If two neighbors in the sequence are
compatible, swapping them does not change the result, and by repeated swaps you
can reach a whole family of sequences, all equivalent. The scheduler is free to
run any of them, and, more usefully, to run the compatible systems of a stretch
at the same time. Grouping sequences that differ only by swaps of independent
neighbors is a classic idea in the theory of concurrency, known as *trace
theory* after Antoni Mazurkiewicz, who introduced it in the late 1970s. The
batches computed by the schedule are one simple way to exploit it: walk the
sequence, and keep adding systems to the current batch as long as they are
compatible with everything in it.

Two caveats keep this honest. First, access sets are *conservative*: they say
which data a system may touch, not what it does with it. Two systems that both
add to a counter conflict according to their access sets, yet give the same
result in either order (Exercise 5). The scheduler cannot know that, so it
orders them anyway. Second, real Bevy does not use the order in which you added
systems: unless you order systems explicitly, conflicting systems run in an
order the executor chooses. Bevy calls such a pair an *ambiguity*, and in
bevy_ecs 0.20.1 a schedule can report ambiguities if you enable
`ScheduleBuildSettings::ambiguity_detection`, which is `LogLevel::Ignore` by
default. Mini-bevy always uses the order of `add_systems`, so it has no
ambiguities, only conflicts.

## Choosing for your own framework

When you build a framework with the pattern (Chapter 14 does it for four
domains), you face the same choice, and the trade-offs above tell you how to
make it.

Choose **sequential** extraction, axum's way, when extractors need to cooperate
or when their order is meaningful. The command-line dispatcher of Chapter 14 is
the clearest case: its `Arg<T>` extractor consumes the next positional argument
from a cursor, so `|Arg(a): Arg<i64>, Arg(b): Arg<i64>|` means "the first, then
the second", and that is exactly what the user expects. Sequential extraction is
also the simplest to implement (`extractor_framework!` generates a sequence of
`match` expressions with early returns) and the easiest to explain: arguments
are extracted from left to right, and the first failure wins.

Choose **independent** extraction, Actix Web's way, when extractions are slow
and do not depend on each other, so that running them together saves time; or
when you want to report every problem at once. A form validator that tells the
user "the name is missing *and* the age is not a number" needs independent
extraction: a sequential one stops at the first error. The price is that
extractors can no longer build on each other, and that anything consumed (like a
body) must be policed at run time or by a convention.

Whichever you choose, document it. The type of a handler cannot tell its reader
whether the order of its arguments matters, so the framework's documentation has
to.

## The same signature, three readings

Step back and compare what the three frameworks do with a function's parameter
list.

- **axum** reads it as a *sequence*: extract the arguments in order, let each
  see what the previous ones did, stop at the first failure. The order of the
  arguments is part of the meaning.
- **Actix Web** reads it as a *collection of independent requests*: start every
  extraction, wait for all of them, combine the results. The order matters
  only for the payload, which is checked at run time.
- **Bevy** reads it as a *declaration of resource usage*: before running anything,
  collect what each system reads and writes, and use that to decide which
  systems may run together.

All three rest on the mechanism of this book: a blanket impl per arity that
gives the library the types of the arguments, one by one. What a library does
with those types (extract them in order, extract them together, analyze them
before running) is a design decision on top of the pattern, and each decision
brings its own guarantees and its own surprises.

## Common confusions

- **"axum runs extractors concurrently."** It awaits them one after another; an
  extractor that waits delays all the extractors after it.
- **"In Actix Web the order of arguments does not matter at all."** Extractions
  are created in order and polled in order on each round; they cannot see each
  other's effects on the request, but the payload goes to whichever extractor
  takes it first.
- **"Affine means the body must be read."** Affine means *at most* once. A
  handler that never reads the body is fine; reading it twice is the error.
- **"Compatible systems share no data."** Two systems that only read the same
  data are compatible. Only a write next to another access makes a conflict.
- **"Conflicting systems give different results in different orders."** They
  *may*. Access sets are conservative: they record what a system may touch, not
  whether its effect commutes with another's.
- **"The scheduler finds conflicts by running the systems."** It finds them from
  the parameter types alone, when the schedule is initialized.

## Summary

- In axum, a handler's argument list is a small program: extractors run in
  order, each can see the effects of the previous ones through `&mut Parts`, and
  the first rejection ends the call. This is sequential (monadic) composition.
- In Actix Web, extractors see the request through `&HttpRequest`, and a tuple of
  extractors starts every extraction and polls the unfinished ones together.
  This is independent (applicative) composition: no dependence between
  arguments, but concurrency, and the possibility of reporting every error.
- The body is an affine resource. axum gives the `Request` by value to the last
  argument only, so two body extractors are a type error; Actix Web gives every
  extractor `&mut Payload`, and the second one finds `Payload::None` at run time.
- A Bevy system parameter has a static part (its accesses, recorded before
  running) and a dynamic part (its value). The scheduler analyzes systems from
  their signatures alone.
- Accesses compose within a system unless they alias a mutable borrow; between
  systems, compatibility is the borrow checker's rule applied to whole systems.
- Compatible systems commute, so they may run in either order or at the same
  time; conflicting systems must be ordered. Access sets are conservative.
- For your own framework: sequential extraction when extractors cooperate or
  order is meaningful, independent extraction when they are slow and unrelated
  or when every error should be reported.

## Exercises

1. Write a mini-axum extractor `Seen(u32)` that counts how many `Seen`
   extractors have run on the same request, itself included, by reading and
   rewriting a header `x-seen`. Predict what a handler with three `Seen`
   arguments returns, for a request without the header and for one with
   `x-seen: 10`.
   *Hint:* each extractor receives the same `&mut Parts`, so it can leave a note
   for the next one.
2. Write two functions that extract two independent values from a request,
   each of which may fail: one sequential (stop at the first error) and one that
   runs both and reports every error.
   *Hint:* with independent extractions, run both and match on the pair of
   results.
3. Predict the batches of these five systems, added in this order, then check
   with a schedule: `a(ResMut<A>)`, `b(Res<A>, ResMut<B>)`, `c(Res<B>)`,
   `d(Res<A>)`, `e(ResMut<C>)`.
   *Hint:* a system joins the current batch only if it is compatible with every
   system already in it.
4. Why can an exclusive system (one that takes `&mut World`) never share a batch
   with another system? And what would go wrong if a system with both
   `Res<Score>` and `ResMut<Score>` were allowed to run?
   *Hint:* think of each parameter as a borrow of part of the world.
5. Find two systems that conflict according to their access sets but give the
   same world in either order, and check both facts with a program.
   *Hint:* the access sets know that a system writes `Score`, not what it writes.
