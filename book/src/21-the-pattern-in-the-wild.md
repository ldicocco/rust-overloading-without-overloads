# The Pattern in the Wild

You open the documentation of a library you have never used. A method accepts "any
function", and its signature has a type parameter named `Args`, `Marker`, `M` or
`Params` that no argument seems to use. A year ago you would have shrugged and
copied the example. Now you know what you are looking at.

This chapter is the test of that claim. First we put the miniatures of Part III
next to the real libraries, running the same code, to find out how honest they
were. Then we visit five libraries that this book has not mentioned yet: two
scripting engines, a WebAssembly runtime, a dependency injection crate and an SDK
for tool servers. None of them has anything to do with the others, and all of
them turn a function's signature into data with the tuple-dispatch pattern. The
problem changes, and so does the tag. What each author put into the tag, and why,
is the interesting part.

**In this chapter you will learn:**
- that one set of handlers and one set of systems run unchanged on the book's
  miniatures and on axum and Bevy, and which small differences show through
- which tags the real libraries infer for your own functions
- how rhai puts five facts about a function into five parameters, and why it then
  chooses overloads at run time
- how wasmtime reads a WebAssembly signature off a closure, and gets the types
  back after erasing them
- why mlua has two ways to accept a function, one with the pattern and one without
- how dptree and rmcp keep apart functions that a plain tuple would confuse
- five questions with which to read any API that accepts "any function"

## Two axums

Chapter 8 rebuilt axum from its source. A rebuild can be wrong in ways that its
own tests do not notice, so let us compare it with the original.
`code/ecosystem/examples/ch21_two_axums.rs` writes a small service once, inside a
macro:

```rust
{{#include ../../code/ecosystem/examples/ch21_two_axums.rs:app}}
```

A `macro_rules!` body is only tokens. `Router`, `get` and `State` mean whatever is
in scope where the macro is invoked, because item names are not hygienic
(Chapter 13). So two modules with different imports give two services:

```rust
{{#include ../../code/ecosystem/examples/ch21_two_axums.rs:modules}}
```

Not one line of the handlers knows which library it runs on. Then the same six
requests go to both:

```rust
{{#include ../../code/ecosystem/examples/ch21_two_axums.rs:compare}}
```

```text
{{#include ../../code/output/ch21_two_axums.txt}}
```

The extractors, the order of the arguments, the state, the `Result` with a status
code and the conversion of results all behave alike. Sending the request does not
look alike, and this is where the miniature left something out:

```rust
{{#include ../../code/ecosystem/examples/ch21_two_axums.rs:send}}
```

mini-axum has a method `handle` that takes a request and returns a response. The
real router is a `tower::Service`: something that is asked whether it is ready,
takes an `http::Request` with a streaming body, and returns a future. All of that
is needed for a server and for middleware. None of it is needed to understand how
a function becomes a handler, which is why Chapter 8 could leave it out.

## Two Bevys

The same trick with systems (`code/ecosystem/examples/ch21_two_bevys.rs`):

```rust
{{#include ../../code/ecosystem/examples/ch21_two_bevys.rs:systems}}
```

```rust
{{#include ../../code/ecosystem/examples/ch21_two_bevys.rs:mini}}
```

```rust
{{#include ../../code/ecosystem/examples/ch21_two_bevys.rs:real}}
```

```text
{{#include ../../code/output/ch21_two_bevys.txt}}
```

Queries, resources and locals agree, including the `Local` that remembers its
value from one run to the next. Two differences did not fit under the macro's
rug, and both are informative.

The first is the attributes. Bevy's `Component` and `Resource` are derived,
because the traits carry settings, such as how a component is stored.

The second is the `mut` in `for (mut position, velocity)`. mini-bevy's query
yields `&mut Position`. Bevy's yields `Mut<Position>`, a smart pointer that notes
the write, so that other systems can ask which positions have *changed*. Writing
through a smart pointer calls `deref_mut`, which needs a mutable variable. With
mini-bevy the `mut` is unnecessary, and the macro has to silence a warning. The
signature of `movement` is the same in both cases: `Query<&mut Position>`
describes a request, and each library decides what to hand out for it. That is the
freedom Chapter 10 found in `SystemParam::Item`.

## The real tags

If the miniatures use the same impls, then the compiler must infer the same tags.
Two helpers ask it, one for each library
(`code/ecosystem/examples/ch21_real_tags.rs`):

```rust
{{#include ../../code/ecosystem/examples/ch21_real_tags.rs:helpers}}
```

The functions are `hello()`, `note(Path<u32>)`, `echo(Method, String)`,
`admin(State<AppState>, Method)`, and three systems. Write down the seven tags
before you look; everything you need is in Chapters 8 and 11.

```rust
{{#include ../../code/ecosystem/examples/ch21_real_tags.rs:axum}}
```

```rust
{{#include ../../code/ecosystem/examples/ch21_real_tags.rs:bevy}}
```

```text
{{#include ../../code/output/ch21_real_tags.txt}}
```

`echo` is `ViaRequest`, because its last argument consumes the body. `admin` is
`ViaParts`. `setup` takes the whole world and is an exclusive system, yet its tag
has the same form as the others. Until Bevy 0.19 it would have said
`IsExclusiveFunctionSystem`. Since 0.20, `&mut World` is a system parameter like
any other (Chapter 11), and the tag shows it.

A helper like `tag_of` is worth remembering. When a handler compiles and you want
to know *how* the library understood it, ask for the tag. When it does not
compile, you get the diagnostics of the real libraries, which Chapter 18
compared. Here is Chapter 8's body that is not the last argument, against axum
itself (`code/compile_fail/ch21_axum_body_not_last.rs`):

```rust
{{#include ../../code/compile_fail/ch21_axum_body_not_last.rs:bad}}
```

```text
{{#include ../../code/compile_fail/ch21_axum_body_not_last.stderr:1:9}}
```

`Handler<_, _>`: the two holes are the tag and the state, and the compiler could
fill neither. The note is axum's own, through `on_unimplemented`. Bevy also words
the first line itself (`code/compile_fail/ch21_bevy_not_a_system.rs` asks for a
system that takes a `u32`):

```text
{{#include ../../code/compile_fail/ch21_bevy_not_a_system.stderr:1:9}}
```

In both cases the message says that the function is not accepted, and in neither
which argument is to blame. Chapter 16 explained why: the search failed for every
arity, and no single failure is "the" reason.

## `rhai`: five facts in five parameters

rhai is a scripting language for Rust programs. You register functions, and
scripts call them (`code/ecosystem/examples/ch21_rhai.rs`):

```rust
{{#include ../../code/ecosystem/examples/ch21_rhai.rs:register}}
```

`register_fn` accepts functions of one and two arguments, of owned values, of
`&str` and of `&mut String`, and one that returns a `Result`. Which trait can do
that? In rhai 1.27.0 (`src/func/register.rs`):

```rust,ignore
pub trait RhaiNativeFunc<A: 'static, const N: usize, const X: bool, R: 'static, const F: bool> {
```

Five parameters. The documentation comment above it says what they are, and a
comment further up gives the reason in words that you could have written: stable
Rust "does not allow distinguishing implementations based purely on parameter
types of traits (`Fn`, `FnOnce` and `FnMut`)". To see the five at work, take four
functions:

```rust
{{#include ../../code/ecosystem/examples/ch21_rhai_tags.rs:functions}}
```

and a helper that prints everything the compiler infers
(`code/ecosystem/examples/ch21_rhai_tags.rs`):

```rust
{{#include ../../code/ecosystem/examples/ch21_rhai_tags.rs:tag}}
```

```text
{{#include ../../code/output/ch21_rhai_tags.txt}}
```

Read it line by line:

- `A` is the argument tuple, the tag of Chapter 7. For `push` it contains
  `Mut<Vec<i64>>` where the function has `&mut Vec<i64>`. `Mut` is an empty marker
  that stands for the reference, because `A` must be one `'static` type, and
  "a `&mut` of any lifetime" is not one type.
- `N` is the arity. It adds nothing to `A` as a tag; it is there so that a method
  can return `[TypeId; N]`.
- `X` says whether the function wants the call's context in front.
- `F` says whether it is fallible, and `R` is then the type inside the `Ok`.

`X` and `F` are *const generic* tags: a `bool` in the trait's parameter list does
the work of axum's `ViaParts` and `ViaRequest`. Why is `F` necessary at all? A
function that returns `Result<i64, _>` matches `Fn(A) -> R` too, with
`R = Result<i64, _>`. Without a flag the two impls overlap; exercise 5 shows it.
With the flag they are different traits, and one question remains: are there now
two proofs for a fallible function? There would be, were it not for a bound that
`Result<i64, _>` does not fulfill: every `R` must be a rhai value, which has to be
`Clone`, and the error type `Box<EvalAltResult>` is not. One impl is left, and
inference succeeds.

### Overloads chosen at run time

Now look again at what was registered: three functions with the name `area`. This
is the ad-hoc overloading of Chapter 1, in a Rust library, on stable. What decides
which one runs?

```rust
{{#include ../../code/ecosystem/examples/ch21_rhai.rs:run}}
```

```text
{{#include ../../code/output/ch21_rhai.txt}}
```

The compiler's part ends when `register_fn` returns. By then each function has
been erased (Chapter 7, step 6) and stored under a hash of its name and its
parameter types, the `TypeId`s that the trait can list. The script is dynamically
typed, so the engine looks at the *values* of the arguments at each call and
searches for the matching function. The last script proves it: `x` may be a number
or a string, which no compile-time overload resolution would accept without
knowing which.

The price is in the line before. `area(3)` has no function for an `i64`, and
nobody finds out before the call. And the choice is exact, with no conversion of
3 to 3.0. In Chapter 12 we asked how an overload set can be closed, open or
extensible. This is the fourth answer: the set is a table, anyone can add to it
while the program runs, and the check moves to run time as well.

## `wasmtime`: a signature becomes a value

wasmtime runs WebAssembly. The host offers functions to the module, and each needs
a WebAssembly signature such as `(param i32 i32) (result i32)`. You could write
the signature next to every closure. `Func::wrap` derives it
(`code/ecosystem/examples/ch21_wasmtime.rs`):

```rust
{{#include ../../code/ecosystem/examples/ch21_wasmtime.rs:wrap}}
```

```text
{{#include ../../code/output/ch21_wasmtime.txt:1:3}}
```

The trait is `IntoFunc<T, Params, Results>` (wasmtime 52.0.1,
`src/runtime/func.rs`). These are the headers of the two impls for a function of
one argument, shortened to what matters here:

```rust,ignore
impl<T, F, A, R> IntoFunc<T, A, R> for F
where
    F: Fn(A) -> R + Send + Sync + 'static,

impl<T, F, A, R> IntoFunc<T, (Caller<'_, T>, A), R> for F
where
    F: Fn(Caller<'_, T>, A) -> R + Send + Sync + 'static,
```

The second is for functions that want access to the store, like `count`. Its tag
has `Caller` in front, as the function has. Could the first impl also match a
closure of two arguments whose first is a `Caller`? The two-argument version of
the first has the tag `(A1, A2)`, and `A1 = Caller<'_, T>` would give the very
same tag. The compiler accepts the pair because the other impl demands
`A1: WasmTy`, and `Caller` is a type of the same crate that does not implement
it. So the reason is a *local* negative fact, the kind that coherence is allowed
to rely on (Chapter 6).

The bound `WasmTy` is also the whitelist. WebAssembly has numbers and references,
and no strings (`code/compile_fail/ch21_wasmtime_string.rs`):

```rust
{{#include ../../code/compile_fail/ch21_wasmtime_string.rs:bad}}
```

```text
{{#include ../../code/compile_fail/ch21_wasmtime_string.stderr:1:13}}
```

The familiar E0277, about a closure this time, and as silent about `String` as
axum was about `body`.

### Getting the types back

`wrap` returns a `Func`: one type for all functions, erased. axum's router stops
there, because it only ever needs to call its handlers with a request. A user of
wasmtime wants to call `add` with two integers. So there is a way back:

```rust
{{#include ../../code/ecosystem/examples/ch21_wasmtime.rs:typed}}
```

```text
{{#include ../../code/output/ch21_wasmtime.txt:4:6}}
```

`typed::<(i32, i32), i32>` states the types again, as a tuple. They are compared
*once* with the stored signature. The result is a `TypedFunc<(i32, i32), i32>`,
whose type now remembers the answer, so that its calls need no further check. A
wrong claim is a readable run-time error. The tuple appears twice in the life of
this function: inferred on the way in, written by you on the way out.

## `mlua`: with the pattern, and without

mlua embeds Lua. Its version 0.12.3 has two ways to turn a Rust function into a
Lua function, and they form a natural experiment. These are the bounds of the
first, `Lua::create_function`, from `src/state.rs`:

```rust,ignore
F: Fn(&Lua, A) -> Result<R> + MaybeSend + 'static,
A: FromLuaMulti,
```

No tag here. The closure always has two parameters, the interpreter and *one*
value `A` that is made from all the Lua arguments. Tuples implement
`FromLuaMulti`, so you write `|_, (a, b): (i64, i64)| Ok(a + b)`. `A` occurs in the
signature of the one `Fn` bound, and one blanket impl is enough. It is the
`area((2.0, 5.0))` of Chapter 19, applied to a definition: a pair of parentheses
buys a much simpler library.

The second, `Function::wrap` in `src/function.rs`, accepts `|a: i64, b: i64|`
directly. It needs a trait, and one impl per arity, up to 16:

```rust,ignore
pub trait LuaNativeFn<A: FromLuaMulti> {
    type Output;

    fn call(&self, args: A) -> Self::Output;
}
```

You know this trait. With other names it is Actix Web's `Handler<Args>` of
Chapter 9: the trait only spreads a tuple over the parameters, and *building* the
tuple is the business of another trait, implemented for tuples.

That other trait has a surprise. In the impl of `FromLuaMulti` for tuples
(`src/multi.rs`), every element must be `FromLua`, except the last, which must be
`FromLuaMulti`:

```rust,ignore
where $($name: FromLua,)*
      $last: FromLuaMulti
```

The last argument may take *all* the remaining Lua values, which is how mlua
supports variadic Lua functions. Where have you seen a last argument with a
stronger trait than the others? In axum, where the last extractor may consume the
body. The reason is the same: only the last can take the rest, because nobody
comes after it.

## `dptree`: injection, and two kinds of function

dptree is the dependency injection crate behind teloxide, a library for Telegram
bots. A handler receives its arguments by type from a container
(`code/ecosystem/examples/ch21_dptree.rs`):

```rust
{{#include ../../code/ecosystem/examples/ch21_dptree.rs:handler}}
```

```rust
{{#include ../../code/ecosystem/examples/ch21_dptree.rs:dispatch}}
```

```text
{{#include ../../code/output/ch21_dptree.txt:1:1}}
```

This is the container of Chapter 14 with a chain of handlers around it. In
dptree 0.5.1 the trait is `Injectable<Output, FnArgs>`, in `src/di.rs`, and it has
to solve a problem that we met in Chapter 9: functions may be `async` or not.
`Fn(A) -> Fut` and `Fn(A) -> Output` are the same shape. axum avoided the
question by accepting only async functions, and Bevy by accepting only synchronous
ones. dptree accepts both, with neither a tag nor a flag: the impl for
synchronous functions is not for the function but for a wrapper,

```rust,ignore
impl<Func, Output, $($generic),*> Injectable<Output, ($($generic,)*)> for Asyncify<Func>
where
    Func: Fn($($generic),*) -> Output + Send + Sync + 'static,
```

A wrapper makes the implementing types different, so there is nothing to tell
apart. Its price is that somebody must write it: `filter` wraps its argument in
`Asyncify` for you, `filter_async` does not, and so the distinction moves into the
*names* of the methods. Compare that with rhai's `F` and with Bevy's marker:
three ways to separate two kinds of function, namely a tag, a wrapper, or a second
name.

### A missing dependency

Chapter 20 ended with a container that the compiler checks. dptree has the other
kind. We take the `Config` away:

```rust
{{#include ../../code/ecosystem/examples/ch21_dptree.rs:missing}}
```

```text
{{#include ../../code/output/ch21_dptree.txt:2:13}}
```

It panics, and the panic names the type and what is there. The second message is
the more interesting one. `type_check` runs no handler. It compares the types that
the whole tree of handlers needs, which `Injectable` can list, with those in the
container, and it can be called once at startup. That is a sound compromise: the
flexibility of a run-time container, with the error at the start of the program
and not at the first message from a user.

> [!NOTE]
> A trait that can list its argument types without a value, like dptree's
> `input_types`, rhai's `param_types` or `SystemParam`'s access of Chapter 10,
> is the most useful by-product of this pattern. It lets a library *inspect*
> functions, where a plain `Box<dyn Fn>` lets it only call them.

## `rmcp`: four adapters

The last library is the youngest kind. rmcp is the Rust SDK for the Model Context
Protocol, with which programs offer tools to language models. A tool is a
function. It may be a method on the server or a free function, async or not, and
its arguments are extracted from the call: the parameters, the server, the request
context. In rmcp 3.17.0 (`src/handler/server/tool.rs`):

```rust,ignore
pub trait CallToolHandler<S, A> {
    fn call(
        self,
        context: ToolCallContext<'_, S>,
    ) -> MaybeBoxFuture<'_, Result<CallToolResponse, crate::ErrorData>>;
}
```

`S` is the server, `A` the tag. Two of the four tag types are

```rust,ignore
pub struct AsyncAdapter<P, Fut, R>(PhantomData<fn(P) -> fn(Fut) -> R>);
pub struct SyncAdapter<P, R>(PhantomData<fn(P) -> R>);
```

and the others are `AsyncMethodAdapter<P, R>` and `SyncMethodAdapter<P, R>`. `P` is
the tuple of arguments. Every piece has a precedent in this book. The *name* of
the tag type says which kind of function it is, like Bevy's `IsFunctionSystem`.
The tuple inside separates the arities. `PhantomData<fn(P) -> R>` keeps the tag
`Send` and `Sync` whatever `P` is (Chapter 6). The arguments implement
`FromContextPart<ToolCallContext<'_, S>>`, which is axum's `FromRequestParts` with
another context. Exercise 4 asks you to work out the rest.

## The table

Here are the libraries of the book that spread a tuple over a function's
parameters, in one place. (warp, in Chapter 15, builds the same thing on lists.)

| Library | Trait | What the tag holds | Kinds told apart by | Arity cap |
|---|---|---|---|---|
| axum 0.8.9 | `Handler<T, S>` | `(M, A, B)` | marker `M` in the tuple | 16 |
| actix-web 4.24.2 | `Handler<Args>` | `(A, B)` | one kind only | 16 |
| bevy_ecs 0.20.1 | `SystemParamFunction<Marker>` | `fn(A, B) -> Out` | marker types | 16 |
| rhai 1.27.0 | `RhaiNativeFunc<A, N, X, R, F>` | `(A, B)` and constants | `bool` parameters | 20 |
| wasmtime 52.0.1 | `IntoFunc<T, Params, Results>` | `(A, B)` or `(Caller, A, B)` | the first element | 17 |
| mlua 0.12.3 | `LuaNativeFn<A>` | `(A, B)` | separate traits | 16 |
| dptree 0.5.1 | `Injectable<Output, FnArgs>` | `(A, B)` | a wrapper, `Asyncify` | 12 |
| rmcp 3.17.0 | `CallToolHandler<S, A>` | `SyncAdapter<(A, B), R>` | four adapter types | 16 |

Read the columns from top to bottom. The second is always a trait with a parameter
that the function's caller never writes. The third always contains the argument
types, because an impl for `F: Fn(A, B)` that does not mention `A` and `B` in its
header is E0207. The last is always a number, because Rust has no variadic
generics. These three columns are the pattern. They are the same everywhere
because the language forces them.

The fourth column is design. As soon as a library accepts more than one kind of
function, it must tell them apart, and each author found a way: something in the
tag, a wrapper around the function, or a second trait or method.

## Reading an unfamiliar API

Turn the table into questions, and you have a method for the next library:

1. **Which trait bounds the function, and which of its parameters appears nowhere
   else?** That is the tag. It is safe to ignore as a user, and the first thing to
   look for as a reader.
2. **What does each argument implement?** This trait is the real documentation: its
   list of implementors says what you may write in a signature. Implement it to
   add your own.
3. **Is any position special?** The first (`Caller`, `NativeCallContext`, `In<T>`)
   or the last (axum's body, mlua's rest).
4. **Which kinds of function are accepted, and how are they told apart?** Async,
   fallible, methods, exclusive.
5. **What happens when something is missing, and when?** A compile error, a check
   at startup, an error in the call.

If a function is rejected, the same list in the same order is a checklist for
finding out why, faster than the diagnostic.

## Common confusions

- **"mini-axum is a small axum that I could use."** It gives the same answers to
  the requests of this chapter. It has no server, no streaming and no middleware.
- **"The tag of a real library is an implementation detail, so printing it is
  pointless."** You should not depend on it in a program. For understanding which
  impl was chosen, nothing is more direct.
- **"rhai overloads functions, so Rust can."** rhai searches a table by the types
  of run-time values. Rust's part is only to store each function together with its
  argument types.
- **"`create_function` in mlua uses the pattern as well."** It takes a closure of
  exactly two parameters, one of them a tuple that you destructure. One impl
  covers it, and there is no arity trait for functions.
- **"More tags make a more powerful library."** Each kind of function that a trait
  accepts is another candidate in every diagnostic. Actix Web accepts one kind and
  has the simplest trait of the table.

## Summary

- The same handlers and systems run on the book's miniatures and on the real
  libraries, with the same results. What the miniatures leave out is the
  environment (services, bodies, change detection), not the pattern.
- rhai encodes arguments, arity, context, result and fallibility in five
  parameters, two of them `bool` constants. The overload is then chosen at run
  time from a table.
- wasmtime turns a closure's types into a signature value, erases them, and lets
  you state them again, checked once.
- mlua has both designs: one tuple parameter without a tag, and spread parameters
  with one. The last argument may take the rest, as in axum.
- dptree separates sync from async with a wrapper type and checks a run-time
  container at startup. rmcp separates four kinds with four tag types.
- What the libraries share is what the language forces: a tag that contains the
  argument types, an extraction trait, and an arity cap. What differs is how they
  tell kinds of functions apart.

## Exercises

1. For rhai, predict the five parameters of `now() -> i64`, of
   `shout(&mut String)`, and of
   `load(NativeCallContext, String, i64) -> Result<String, Box<EvalAltResult>>`.
   Then print them. *Hint:* is the context an argument of the script's call?

2. Build a miniature of rhai's engine with the standard library: `register` takes
   a name and a function of one or two arguments, and `call` takes a name and a
   `Vec<Box<dyn Any>>` and chooses the overload by the types of the values.
   *Hint:* the key of the table is the name and a list of `TypeId`s, and the tag
   is a plain tuple.

3. Write an extractor `ApiKey` for the real axum. It reads the header `x-api-key`
   and rejects a request without it with 401. Which trait do you implement, and
   what follows for the position of the argument? *Hint:* compare with the
   extractors of Chapter 8; `FromRequestParts` has an associated type for the
   rejection.

4. rmcp accepts a method that takes `&self` and one parameter and returns a boxed
   future, and a free function that takes one parameter and returns a plain value.
   Which of the four adapter types tags which, and why would the plain tuple
   `(P1,)` not be enough for both? *Hint:* write the `Fn` bound of each, with the
   return type, and ask whether one function could satisfy two of them.

5. Write rhai's two impls for one-argument functions, for `R` and for
   `Result<R, String>`, on a trait `NativeFunc<A, R>` without the flag `F`. Which
   error do you get, and would a bound on `R` help? *Hint:* does `R` in the first
   impl exclude `Result`?
