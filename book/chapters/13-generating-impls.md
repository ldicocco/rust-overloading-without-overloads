# Chapter 13 · Generating the Impls: Declarative and Procedural Macros

Every framework in Part III contains a line that looks like an incantation. In
axum 0.8.9 it is `all_the_tuples!(impl_handler);`. In bevy_ecs 0.20.1 it is
`all_tuples!(impl_system_function, 0, 16, F);`. In the standard library it is
`tuple_impls!(E D C B A Z Y X W V U T);`. Each of these lines writes a dozen or
more trait impls that differ only in how many type parameters they have. They
exist because Rust has no way to say "for every tuple": a generic parameter
stands for one type, never for a list of types of any length. So libraries
write one impl per length, and they do not write them by hand.

This chapter is about generating those impls. We start with the impls written
by hand, to see exactly what repeats. Then we let declarative macros
(`macro_rules!`) write them: one invocation per arity, then one recursive
invocation for all of them, then axum's style of passing a macro to another
macro. Declarative macros cannot count, so we move to procedural macros, and
read `all_tuples!` and `all_tuples_split!` from this book's `overload-macros`
crate, which use nothing but the compiler's own `proc_macro` library. We finish
with where real libraries stop, what the generated impls cost, and a tour of how
`#[overloads]` from Chapter 12 takes an impl block apart without a parser.

**In this chapter you will learn:**
- why "for every tuple" must be written as one impl per arity, and what those
  impls have in common
- how `macro_rules!` repetitions write one impl from a list of names, and the
  destructuring trick that turns type names into variable names
- how a recursive macro writes every arity from a single invocation, as the
  standard library does
- how a macro can take another macro as an argument, axum's `all_the_tuples!`
- where std, serde, axum and Bevy stop, and what a 13-tuple tells you about it
- how a procedural macro with no dependencies builds token streams, chooses
  spans, and reports errors with `compile_error!`
- how hygiene and spans decide where generated names resolve and where errors
  point
- what the generated impls cost in compile time, code size and documentation

## One impl per arity, by hand

We need a trait to generate impls of. `Describe` returns a description of every
element of a tuple (`code/examples/ch13_by_hand.rs`):

```rust
/// Describe every element of a tuple.
trait Describe {
    fn describe(&self) -> Vec<String>;
}
```

Here are the impls for tuples of zero to three elements:

```rust
impl Describe for () {
    fn describe(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<A: Debug> Describe for (A,) {
    fn describe(&self) -> Vec<String> {
        vec![format!("{:?}", self.0)]
    }
}

impl<A: Debug, B: Debug> Describe for (A, B) {
    fn describe(&self) -> Vec<String> {
        vec![format!("{:?}", self.0), format!("{:?}", self.1)]
    }
}

impl<A: Debug, B: Debug, C: Debug> Describe for (A, B, C) {
    fn describe(&self) -> Vec<String> {
        vec![
            format!("{:?}", self.0),
            format!("{:?}", self.1),
            format!("{:?}", self.2),
        ]
    }
}
```

```text
[]
["1"]
["\"two\"", "2.0"]
["'3'", "[3]", "Some(3)"]
```

Look at what changes from one impl to the next: the list of type parameters
(`A`, then `A, B`, then `A, B, C`), the bounds (one `Debug` per parameter), the
tuple type, and the body, which mentions each element once. Everything else is
identical. What we want to say is one sentence: *for every `n`, and all types
`A1` to `An` that implement `Debug`, the tuple `(A1, .., An)` implements
`Describe`*. Rust's generics can quantify over one type at a time, but not over
a list of types of unknown length, so the sentence cannot be written. What we
can write is a finite number of its instances, up to some arity. Chapter 16
calls this a *finite approximation* of the sentence, and Chapter 15 shows two
ways to escape it.

The body has one more problem for a macro: it uses `self.0`, `self.1`,
`self.2`. A macro given the names `A, B, C` has no way to produce the numbers
`0, 1, 2`, because `macro_rules!` cannot count. The next section avoids the
numbers altogether.

## A macro for one arity

Here is a declarative macro that writes the impl for a list of type names
(`code/examples/ch13_repetition.rs`):

```rust
macro_rules! impl_describe {
    ($($T:ident),*) => {
        // The type names double as variable names in the pattern below, which
        // is not the usual style for variables: silence the lint.
        #[allow(non_snake_case)]
        impl<$($T: Debug),*> Describe for ($($T,)*) {
            fn describe(&self) -> Vec<String> {
                let ($($T,)*) = self;
                vec![$(format!("{:?}", $T)),*]
            }
        }
    };
}
```

The matcher `$($T:ident),*` accepts a comma-separated list of identifiers,
possibly empty, and binds each one to `$T`. In the transcriber, every
`$( ... )*` group is repeated once per name, with `$T` replaced by that name:

- `impl<$($T: Debug),*>` becomes `impl<A: Debug, B: Debug>`;
- `($($T,)*)` becomes `(A, B,)`: a trailing comma after every element, which
  is harmless for two elements and essential for one, since `(A,)` is a tuple
  and `(A)` is not;
- `let ($($T,)*) = self;` becomes `let (A, B,) = self;`.

That last line is the trick that replaces `self.0` and `self.1`. It
destructures the tuple and binds each element to a *variable named after its
type parameter*. `A` the type and `A` the variable can coexist, because types
and values live in different namespaces. The only objection comes from a lint,
`non_snake_case`, which expects variables in lowercase, so the macro silences
it. Since `self` is a reference, `&(A, B)`, the pattern binds references, `A:
&A`, which is all `format!` needs. You will find exactly this trick in axum's
`impl_handler!`, which writes `let $ty = match $ty::from_request_parts(..)`, in
Bevy's tuple impls, and in `extractor_framework!` (Chapter 14).

We invoke the macro once per arity:

```rust
impl_describe!();
impl_describe!(A);
impl_describe!(A, B);
impl_describe!(A, B, C);
impl_describe!(A, B, C, D);
impl_describe!(A, B, C, D, E);
impl_describe!(A, B, C, D, E, F);
```

Before you run it: `impl_describe!()` receives an empty list. What does it
produce, and does it compile?

```text
[]
["\"two\"", "2.0"]
["1", "2", "3", "4", "5", "6"]
```

It produces `impl<> Describe for () { .. let () = self; vec![] }`, which is
valid Rust: empty generic parameters, the unit type (the empty tuple), an empty
pattern and an empty vector. The zero-arity case matters more than it seems: in
a handler framework it is the impl that accepts functions with no arguments.

Seven invocations for seven arities are better than seven impls, but the list
of invocations is still written by hand, and it must be extended by hand. We
can do better.

## Every arity from one invocation

A declarative macro can invoke itself. That lets one invocation walk down a
list of names and emit an impl at every step
(`code/examples/ch13_every_prefix.rs`, which reuses the `impl_describe!` macro
above):

```rust
/// `impl_every_prefix!([] A B C)` emits `impl_describe!()`,
/// `impl_describe!(A)`, `impl_describe!(A, B)` and `impl_describe!(A, B, C)`.
/// The brackets hold the names already used; each step moves one more in.
macro_rules! impl_every_prefix {
    // Nothing left to move: emit the last impl and stop.
    ([$($done:ident)*]) => {
        impl_describe!($($done),*);
    };
    // Emit the impl for the current prefix, then recurse with one more name.
    ([$($done:ident)*] $next:ident $($rest:ident)*) => {
        impl_describe!($($done),*);
        impl_every_prefix!([$($done)* $next] $($rest)*);
    };
}

impl_every_prefix!([] A B C D E F G H I J K L);
```

The macro has two arms. The brackets hold the names already used, and the rest
of the input holds the names still to come. Here is how
`impl_every_prefix!([] A B C)` expands, one step at a time:

| Invocation | Arm | Emits | Then invokes |
|---|---|---|---|
| `([] A B C)` | second | `impl_describe!()` | `([A] B C)` |
| `([A] B C)` | second | `impl_describe!(A)` | `([A B] C)` |
| `([A B] C)` | second | `impl_describe!(A, B)` | `([A B C])` |
| `([A B C])` | first | `impl_describe!(A, B, C)` | nothing: done |

The second arm matches as long as there is a name after the brackets: it emits
the impl for the current prefix and recurses with one more name moved inside.
When no name is left, the first arm emits the last impl and stops. With twelve
names, one line generates the impls for arities 0 to 12:

```text
[]
["1", "'b'", "\"c\""]
12 elements
```

Recursion has a price: each step is one more level of macro expansion, and the
compiler limits how deep expansion may go (the crate attribute
`#![recursion_limit = "..."]` raises the limit). A dozen or two levels are far
below it. `extractor_framework!` in Chapter 14 uses this exact technique, with
the names `A1` to `A12`.

### The standard library does the same

The impls of `PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Default` for tuples are
written with a recursive macro too. Here are its first arms, quoted verbatim
from `core/src/tuple.rs` in the source of Rust 1.101.0 (the rust-src component),
and its single invocation, at the end of the file:

```rust
macro_rules! tuple_impls {
    // Stopping criteria (1-ary tuple)
    ($T:ident) => {
        tuple_impls!(@impl $T);
    };
    // Running criteria (n-ary tuple, with n >= 2)
    ($T:ident $( $U:ident )+) => {
        tuple_impls!($( $U )+);
        tuple_impls!(@impl $T $( $U )+);
    };
    // ... the arm `(@impl $( $T:ident )+)` writes the impls for one tuple
}

tuple_impls!(E D C B A Z Y X W V U T);
```

The std version peels names off the *front* instead of collecting them in an
accumulator: `tuple_impls!(E D C)` first recurses on `D C`, then emits the
impls for `(E, D, C)`. It produces the suffixes of the list rather than its
prefixes, which comes to the same thing: one impl per length, here from 1 to
12, since the list has twelve names. (The unit type `()` has its own,
hand-written impls.) The third arm, marked with `@impl`, is a common
convention: a literal token that no outside caller would write, used to reach
an "internal" arm of the macro.

## Passing a macro to a macro

axum has a different problem. Its handler impls need the arguments split into
an initial segment and a last element, because the last argument may consume
the request body (Chapter 8). And it needs that list in several places: for
handlers, for middleware written as functions, for extractors that are tuples.
So axum writes the list once, as a macro that takes *the name of another macro*
and invokes it once per arity. Here is the same idea on a smaller scale
(`code/examples/ch13_split_last.rs`):

```rust
/// Split a tuple into all its elements but the last, and the last.
trait SplitLast {
    type Init;
    type Last;
    fn split_last(self) -> (Self::Init, Self::Last);
}
```

```rust
macro_rules! impl_split_last {
    ([$($I:ident),*], $L:ident) => {
        #[allow(non_snake_case)]
        impl<$($I,)* $L> SplitLast for ($($I,)* $L,) {
            type Init = ($($I,)*);
            type Last = $L;
            fn split_last(self) -> (Self::Init, Self::Last) {
                let ($($I,)* $L,) = self;
                (($($I,)*), $L)
            }
        }
    };
}
```

```rust
/// Like axum's `all_the_tuples!`: a fixed list of invocations of whatever
/// macro it is given. Here it stops at four.
macro_rules! all_the_tuples {
    ($name:ident) => {
        $name!([], T1);
        $name!([T1], T2);
        $name!([T1, T2], T3);
        $name!([T1, T2, T3], T4);
    };
}

all_the_tuples!(impl_split_last);
```

```text
init = (1, "two", 3.0), last = 'x'
init = (), last = "solo"
```

`all_the_tuples!` takes an identifier, `$name`, and expands to
`$name!([], T1); $name!([T1], T2); ...`. Passing `impl_split_last` makes those
invocations of `impl_split_last!`. The matcher of `impl_split_last!`,
`[$($I:ident),*], $L:ident`, takes the bracketed initial segment and the last
name apart, and the transcriber can treat them differently: here `Init` is the
tuple of the initial names and `Last` the last one; in axum, the initial names
get the bound `FromRequestParts<S>` and the last one `FromRequest<S, M>`.

In axum-core 0.5.6 the macro is in `src/macros.rs`, marked
`#[rustfmt::skip]`, and lists sixteen invocations, from `$name!([], T1);` to
`$name!([T1, .., T15], T16);`. The same file has a second list,
`all_the_tuples_no_last_special_case!`, with plain lists `$name!(T1, T2)`, used
where the last element is not special, for example for the impls of
`IntoResponse` for tuples (`src/response/into_response.rs`). Both are written
out by hand: a list of sixteen lines is easy to read and never changes.

## Where libraries stop

Every library picks a maximum arity, and the choices differ. Here are the ones
this book's code relies on, each checked in the source of the version given:

| Library (version) | What is implemented for tuples | Arities | How the impls are written |
|---|---|---|---|
| std (Rust 1.101.0) | `PartialEq`, `Ord`, `Default`, `Debug`, `Hash`, ... | up to 12 | recursive macros; `Hash` with one invocation per arity |
| serde 1.0.230 (in `serde_core`) | `Serialize`, `Deserialize` | up to 16 | one invocation with a table: `16 => (0 T0 1 T1 ..)` |
| axum 0.8.9 | `Handler` (arguments of a handler) | 0 to 16 | `all_the_tuples!`, written by hand |
| bevy_ecs 0.20.1 | system functions; `SystemParam` | 0 to 16 | `all_tuples!` from `variadics_please` |
| bevy_ecs 0.20.1 | `QueryData`; `Bundle` | 0 to 15 | `all_tuples!`, `all_tuples_enumerated!` |
| bevy_ecs 0.20.1 | `IntoScheduleConfigs` | 1 to 20 | `all_tuples!` |
| mini-bevy (this book) | parameters, systems, configs; queries | 12; 8 | `all_tuples!` from `overload-macros` |

What happens one element past the limit? (`code/compile_fail/ch13_thirteen_tuple.rs`):

```rust
pub fn caller() -> String {
    let twelve = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
    let thirteen = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13);
    format!("{twelve:?} {thirteen:?}")
}
```

Before you read the error: is a 13-tuple of integers printable, just more
slowly or with a warning?

```text
error[E0277]: `({integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer})` doesn't implement `Debug`
 --> compile_fail/ch13_thirteen_tuple.rs:8:25
  |
8 |     format!("{twelve:?} {thirteen:?}")
  |                         ^^^^^^^^^^^^ `({integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer})` cannot be formatted using `{:?}` because it doesn't implement `Debug`
  |
  = help: the trait `Debug` is not implemented for `({integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer}, {integer})`
  = help: the following other types implement trait `Debug`:
            (T₁, T₂, …, Tₙ) up to tuples of arity 12
          and 5 others
```

It is not printable at all. The 12-tuple on the line before is fine; the
13-tuple has no `Debug` impl, because no impl was ever written for it. The
label points at `{thirteen:?}`, the use that needs the impl. The first `help`
restates the missing impl. The second is worth a careful look: instead of
listing twelve separate impls for tuples, it shows one line, "(T₁, T₂, …, Tₙ)
up to tuples of arity 12", the way a variadic impl would read if Rust had
them. The standard library's documentation shows these impls in the same
compact form, because std marks them for rustdoc. In `core/src/fmt/mod.rs` (and
again in `core/src/tuple.rs`), a helper macro gives the impl for the 1-tuple two
attributes and hides the others from the documentation (quoted verbatim):

```rust
macro_rules! maybe_tuple_doc {
    ($a:ident @ #[$meta:meta] $item:item) => {
        #[doc(fake_variadic)]
        #[doc = "This trait is implemented for tuples up to twelve items long."]
        #[$meta]
        $item
    };
    ($a:ident $($rest_a:ident)+ @ #[$meta:meta] $item:item) => {
        #[doc(hidden)]
        #[$meta]
        $item
    };
}
```

`#[doc(fake_variadic)]` is an unstable rustdoc attribute (it needs the internal
`rustdoc_internals` feature, which the standard library may use and you may
not on stable Rust). It tells rustdoc to show the impl as if it were written
for `(T₁, T₂, …, Tₙ)`. serde 1.0.230 uses it only when its documentation is
built on docs.rs (`#[cfg_attr(docsrs, doc(fake_variadic))]`). Bevy writes it
in front of the callback of `all_tuples!`, and `variadics_please` arranges the
impls the way std does: the attribute and a sentence about the arity range on
the one-element impl, `doc(hidden)` on the others, both only when the
documentation is built on docs.rs.

## Procedural macros: counting for the macro

Every technique so far needs the list of names written out somewhere, because a
declarative macro cannot turn the number 16 into the names `T0` to `T15`. It can
only rearrange tokens it was given. A *procedural macro* can. It is a Rust
function, compiled before your crate and run by the compiler, that receives a
`TokenStream` and returns another. Inside, it is ordinary Rust: loops,
arithmetic, `format!`.

Procedural macros must live in their own crate, with `proc-macro = true` in its
manifest. Most are written with two helper crates, `syn` (a parser for Rust
syntax) and `quote` (a template language for producing tokens). This book's
`overload-macros` crate (`code/crates/overload-macros`) uses neither: only the
`proc_macro` library that comes with the compiler. That keeps the workspace free
of dependencies, and it shows what the helpers would hide.

### Tokens

A `TokenStream` is a sequence of `TokenTree`s, and a token tree is one of four
things:

| Kind | Examples | Notes |
|---|---|---|
| `Ident` | `impl`, `T0`, `my_macro` | keywords are identifiers too |
| `Punct` | `,` `!` `<` `>` `:` | one character; `::` is two puncts, the first *joint* |
| `Literal` | `16`, `"text"`, `2.5` | numbers, strings, characters |
| `Group` | `( .. )`, `[ .. ]`, `{ .. }` | a delimited token stream; `< >` is *not* a group |

Every token also has a `Span`: the place in the source it came from, which is
where an error about it will point.

### `all_tuples!`

`all_tuples!(callback, MIN, MAX, Name)` invokes `callback!` once for every arity
from `MIN` to `MAX`, with the names `Name0`, `Name1`, and so on. Here is the
macro:

```rust
/// Invoke `callback!` once for every arity from `MIN` to `MAX` (inclusive).
///
/// ```
/// use overload_macros::all_tuples;
///
/// trait Arity {
///     const ARITY: usize;
/// }
/// macro_rules! impl_arity {
///     ($($T:ident),*) => {
///         impl<$($T),*> Arity for ($($T,)*) {
///             const ARITY: usize = <[&str]>::len(&[$(stringify!($T)),*]);
///         }
///     };
/// }
/// all_tuples!(impl_arity, 0, 4, T);
///
/// assert_eq!(<(u8, char, bool)>::ARITY, 3);
/// ```
#[proc_macro]
pub fn all_tuples(input: TokenStream) -> TokenStream {
    let args = match parse_tuple_args(input) {
        Ok(args) => args,
        Err((msg, span)) => return compile_error(&msg, span),
    };
    (args.min..=args.max)
        .map(|n| {
            let elements = (0..n).map(|i| element(&args.names, i));
            invoke(&args.callback, join(elements))
        })
        .collect()
}
```

The attribute `#[proc_macro]` makes the function a function-like macro, called
as `all_tuples!(..)`. The function does three things. First,
`parse_tuple_args` splits the input at its top-level commas and checks it: a
callback (any tokens up to the first comma, so a path such as
`$crate::some_macro` works too), two integer literals and at least one name. If
the check fails, the function returns an invocation of `compile_error!` instead,
which the section on reporting errors explains. Second, it maps every arity `n`
from `MIN` to `MAX` to one invocation: `(0..n).map(..)` yields the first `n`
elements, `join` puts commas between them, and `invoke` wraps the list: it
emits the callback's tokens, a `!` punct, a parenthesized group with the list,
and a `;`. Third, `collect()` concatenates the invocations into one
`TokenStream`, which implements `FromIterator<TokenStream>`. The elements come
from a small helper:

```rust
/// The `i`-th element of a tuple: `T3`, or `(P3, M3)` with several names.
fn element(names: &[Ident], i: usize) -> TokenStream {
    let ident = |name: &Ident| -> TokenStream {
        TokenTree::Ident(Ident::new(&format!("{name}{i}"), name.span())).into()
    };
    match names {
        [name] => ident(name),
        _ => paren(join(names.iter().map(ident))),
    }
}
```

The closure `ident` makes the identifier for one name. `Ident::new` creates a
new identifier from a string, here `format!("{name}{i}")`, and its second
argument is the identifier's span: `name.span()`, the span of the name the
caller wrote. That choice decides where errors about generated code point, as
we will see. The `match` on the slice of names chooses the shape. With one
name, the pattern `[name]` matches, and element 3 is the identifier `T3`. With
several names, element 3 is a parenthesized group, `(P3, M3)`: `join` puts
commas between the identifiers, and `paren`, a one-line helper, wraps them in a
`Group` delimited by parentheses.

The split variant writes axum's shape. It reuses the same helpers and wraps the
initial segment in a bracketed group:

```rust
/// Invoke `callback!([T1, .., Tn-1], Tn)` for every arity `n` from `MIN` to `MAX`.
///
/// ```
/// use overload_macros::all_tuples_split;
///
/// trait Last {
///     type Last;
/// }
/// macro_rules! impl_last {
///     ([$($I:ident),*], $L:ident) => {
///         impl<$($I,)* $L> Last for ($($I,)* $L,) {
///             type Last = $L;
///         }
///     };
/// }
/// all_tuples_split!(impl_last, 1, 4, T);
///
/// let last: <(u8, char, bool) as Last>::Last = true;
/// assert!(last);
/// ```
#[proc_macro]
pub fn all_tuples_split(input: TokenStream) -> TokenStream {
    let args = match parse_tuple_args(input) {
        Ok(args) => args,
        Err((msg, span)) => return compile_error(&msg, span),
    };
    if let [_, second, ..] = args.names.as_slice() {
        return compile_error(
            "all_tuples_split! takes exactly one name",
            second.span(),
        );
    }
    if args.min < 1 {
        let msg = "all_tuples_split! needs MIN >= 1: every tuple needs a last element";
        return compile_error(msg, Span::call_site());
    }
    (args.min..=args.max)
        .map(|n| {
            let init = join((1..n).map(|i| element(&args.names, i)));
            let init = TokenTree::Group(Group::new(Delimiter::Bracket, init));
            invoke(&args.callback, join([init.into(), element(&args.names, n)]))
        })
        .collect()
}
```

It checks two more things first: the slice pattern `[_, second, ..]` matches
when the caller gave a second name, and the error then points at that name;
and `MIN` must be at least 1. Then, for every arity `n`, elements 1 to `n - 1`
go into the bracketed group, and `join` separates the group from element `n`
with a comma.

Its doc comment (part of the listing) is a test: `cargo test` compiles and runs
the code in it, so the documentation of a macro cannot silently drift from its
behavior.

Before we use them, let us look at exactly what they produce. A callback that
prints its input with `stringify!` makes the invocations visible
(`code/examples/ch13_show_invocations.rs`):

```rust
/// Print the tokens this macro receives, as a string.
macro_rules! show {
    ($($input:tt)*) => {
        println!("callback!({});", stringify!($($input)*));
    };
}

fn main() {
    all_tuples!(show, 0, 3, T);
    println!();
    all_tuples_split!(show, 1, 3, T);
}
```

Before you run it: how many invocations does `all_tuples!(show, 0, 3, T)`
produce, and what is the first one? Where does `all_tuples_split!` start
counting?

```text
callback!();
callback!(T0);
callback!(T0, T1);
callback!(T0, T1, T2);

callback!([], T1);
callback!([T1], T2);
callback!([T1, T2], T3);
```

`all_tuples!` produces four invocations for the four arities 0 to 3, starting
with an empty one and numbering names from 0. `all_tuples_split!` starts at
arity 1, because a tuple with a last element has at least one element, and
numbers names from 1, as axum does. The callback `show!` accepts any tokens
(`$($input:tt)*`), which makes it a handy tool for looking inside any macro that
calls another.

With the two macros, the handwritten lists disappear
(`code/examples/ch13_all_tuples.rs`, which defines `Describe` and `SplitLast`
with the macros shown earlier):

```rust
// impl_describe!(); impl_describe!(T0); ... impl_describe!(T0, .., T11);
all_tuples!(impl_describe, 0, 12, T);

// impl_split_last!([], T1); ... impl_split_last!([T1, .., T11], T12);
all_tuples_split!(impl_split_last, 1, 12, T);
```

```text
["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "'L'"]
11 + 'L'
```

### Hygiene and spans

Where a generated name *resolves* is a separate question from where an error
about it points, and the two kinds of macros answer it differently.

In a `macro_rules!` macro, a local variable that the transcriber itself writes,
say `let count = 0;`, is *hygienic*: it lives in the macro's own scope, and
cannot clash with a variable called `count` at the call site. Names that come
from the input, such as `$T` in `impl_describe!`, behave as if the caller had
written them. That is why `let ($($T,)*) = self;` works: the variables are made
from the caller's tokens.

A procedural macro decides for each identifier it creates, through its span.
`Span::call_site()` makes the identifier behave as if it were written at the
place of the macro call, with no hygiene at all; `Span::mixed_site()` gives the
`macro_rules!` behavior for local variables. `all_tuples!` and
`all_tuples_split!` give the names they create the span of a name from their
input (`name.span()`), which resolves like the call site and points errors at
the name the caller wrote. Exercise 1 shows the same effect with a declarative
macro: an error about a generated generic parameter lands on the identifier in
the invocation.

### Several names per element

The several-names form exists because impls often need two parallel lists of
identifiers. Bevy's impl for tuples of system collections needs a type for
each system and a type for each system's marker (`(P, S)` in bevy_ecs 0.20.1's
`src/schedule/config.rs`). The example in the documentation of
`variadics_please` 2.0.0, the crate Bevy uses, needs a type and a variable for
each element. Our version of that example, `Append`, adds one element at the
end of a tuple (`code/examples/ch13_multiple_names.rs`):

```rust
/// Add one element at the end of a tuple: `(1, 'a').append("b")` is
/// `(1, 'a', "b")`. The result type depends on the element: a generic
/// associated type.
trait Append {
    type Out<Item>;
    fn append<Item>(self, item: Item) -> Self::Out<Item>;
}

macro_rules! impl_append {
    ($(($P:ident, $p:ident)),*) => {
        impl<$($P),*> Append for ($($P,)*) {
            type Out<Item> = ($($P,)* Item,);
            fn append<Item>(self, item: Item) -> Self::Out<Item> {
                let ($($p,)*) = self;
                ($($p,)* item,)
            }
        }
    };
}

// impl_append!(); impl_append!((P0, p0)); impl_append!((P0, p0), (P1, p1)); ...
all_tuples!(impl_append, 0, 8, P, p);
```

```text
(1, 'a', "b")
(i32, char, &str)
```

Each element of the list is a pair, `(P0, p0)`, and the matcher
`$(($P:ident, $p:ident)),*` takes the pairs apart. The uppercase names become
type parameters and the lowercase names variables, so this version needs no
`#[allow(non_snake_case)]`. `Out<Item>` is a generic associated type: the result
of appending depends on the type of the item appended. The second output line
shows the type of the final tuple; `std::any::type_name_of_val` reports it in a
format that is meant for people and is not guaranteed to stay the same across
Rust versions.

`variadics_please` 2.0.0 has two more macros, `all_tuples_enumerated!` (which
also passes the index of each element) and `all_tuples_with_size!` (which also
passes the arity), and it lets the caller put `#[doc(fake_variadic)]` before the
callback, as described above. Our `all_tuples!` has neither feature.

### Reporting errors

A procedural macro that receives bad input should not panic: the compiler
would report "proc macro panicked" at the macro call, with the panic message,
but could not point at the token that is wrong. The convention is to return an
invocation of `compile_error!("message")`, a built-in macro that makes
compilation fail with that message. The span given to those tokens decides
where the error points (`code/compile_fail/ch13_bad_macro_input.rs`):

```rust
all_tuples!(impl_arity, 4, 2, T);
```

```text
error: MIN must not be greater than MAX
  --> compile_fail/ch13_bad_macro_input.rs:20:25
   |
20 | all_tuples!(impl_arity, 4, 2, T);
   |                         ^
```

The error has no code, because the macro, not the compiler, decided the input
was wrong. It points exactly at `4`: `parse_tuple_args` kept the span of the
`MIN` literal and the function `compile_error` in `overload-macros` stamps that
span on every token it emits. Chapter 12 showed the opposite choice: the impls
generated by `#[overloads]` carry the span of the attribute, so a conflict
between two of them is reported at `#[overloads]` rather than at the two
methods.

## A tour of `#[overloads]`

`all_tuples!` reads four simple arguments. `#[overloads]` (Chapter 12) reads a
whole impl block, which is the kind of job `syn` exists for. Doing it with
plain token trees shows what any parser of Rust syntax has to care about. The
code is in `code/crates/overload-macros/src/lib.rs`; here is what each function
does.

1. **`overloads`**, the entry point, receives two token streams: the
   attribute's arguments (which must be empty) and the item. An attribute macro
   *replaces* the item with whatever it returns.
2. **`expand_overload`** walks the item with a small `Cursor` (an iterator over
   the slice of tokens that can also peek at the next one): outer attributes
   (each is a `#` punct followed by a bracketed group), the identifier `impl`,
   optional generics, the self type, and the body, which is the last token, a
   brace-delimited group. It refuses trait impls (a `for` in the header) and
   `where` clauses. Generics are the first trap: `<` and `>` are not delimiters
   but ordinary puncts, so the macro counts them to find the closing `>`, and
   must not count the `>` of a `->` inside a bound such as `F: Fn() -> u8`.
3. **`split_items`** cuts the body into items. A method ends at the first
   brace-delimited group after the keyword `fn` (its body); anything else ends
   at a `;` or at a brace-delimited group.
4. **`parse_method`** takes a method apart: attributes, visibility (`pub`,
   possibly followed by a group such as `(crate)`), qualifiers, name, generics,
   the parenthesized parameter list, an optional `-> Type`, an optional `where`
   clause, the body. The parameter list is split at commas, but only at commas
   outside `<..>`, because `HashMap<K, V>` contains one. The first parameter is
   the receiver if it contains the identifier `self`. Every other parameter is
   split into pattern and type at the first `:` that is not half of a `::`; the
   macro tells them apart by the spacing of the punct, since the first colon of
   `::` is *joint* with the next.
5. **`overload_set`** writes, for one overloaded name, the hidden trait, the
   impls and the forwarding method that Chapter 12 showed expanded. Fixed
   parts of the output are written as source text and parsed
   (`"type Output;".parse()`), while the user's tokens (types, patterns, bodies)
   are copied as they are, spans included. That is why an error inside a
   clause's body still points into the user's code.

The whole macro is a few hundred lines. With `syn`, the parsing steps would
shrink to a few calls, at the cost of a dependency.

## Choosing a technique

Each technique in this chapter is used by a real library, for a reason:

| Technique | The list of arities is | Good for | Used by |
|---|---|---|---|
| impls by hand | the impls themselves | two or three arities | small crates |
| one invocation per arity | a list of invocations | readable, greppable lists | std's `Hash` |
| a recursive macro | one invocation with all the names | changing the cap in one place | std's `PartialEq`; `extractor_framework!` |
| a macro that takes a macro | a list written once, reused | several traits over the same arities | axum's `all_the_tuples!` |
| a procedural macro | two numbers | many traits, large caps, generated names | Bevy (`variadics_please`) |

The trade-off is the usual one between simple and powerful. A list of sixteen
invocations is easy to read and needs no explanation; a recursive macro is
shorter but must be understood; a procedural macro needs a separate crate, and
its output is invisible until you print it, as we did with `show!`.

Other crates describe "an impl for every tuple" as a template or as an attribute.
Chapter 20 compares them on the handler impl.

## What the generated impls cost

Generating impls is cheap to write and not free to compile:

- **Compile time.** Every impl is type-checked once, whether it is used or not.
  And every call that needs one of these traits makes the compiler look for the
  impl that fits among one impl per arity (Chapter 7 draws that search). The
  cost of one search is small; it is paid again for every handler, system or
  tuple in a program.
- **Code size.** None. A generic impl produces machine code only when it is
  used with concrete types (monomorphization, Chapter 16). The impls for arity
  15 cost nothing in a program whose handlers have at most four arguments.
- **Documentation.** Sixteen near-identical impls make a trait's page hard to
  read; hence `#[doc(fake_variadic)]` in std and in the libraries that can use
  it.
- **Diagnostics.** When no impl applies, the compiler lists candidates, and
  sixteen candidates are mostly noise; Chapters 8 and 18 show how
  `#[diagnostic::do_not_recommend]` hides them.

## Common confusions

- **"`macro_rules!` can count."** It cannot produce `T0` to `T15` from the number
  16, or `0, 1, 2` from three names. It rearranges tokens it was given. Counting
  needs a list written out, a recursion over a list, or a procedural macro.
- **"Naming a variable after a type parameter breaks something."** Types and
  values live in different namespaces, so `let (A, B) = self;` is fine; only the
  `non_snake_case` lint complains.
- **"Arity zero needs no impl."** The unit type `()` is the empty tuple, and its
  impl is the one that accepts functions or tuples with no elements. Forgetting
  it rejects `|| ...` handlers.
- **"A 13-tuple works, just without the convenience impls."** There is no impl
  at all for it: `Debug`, `PartialEq`, `Default` and the rest stop at 12.
  Nest tuples, or use an array or a struct.
- **"Unused generated impls make the binary bigger."** Generic impls produce no
  code until they are used with concrete types.
- **"Procedural macros need `syn` and `quote`."** They make writing one easier,
  but `proc_macro` alone is enough, as `overload-macros` shows.

## Summary

- Rust cannot quantify over lists of types, so "for every tuple" is written as
  one impl per arity, up to a cap.
- A `macro_rules!` repetition writes one impl from a list of names; the
  destructuring trick, `let ($($T,)*) = self;`, replaces the numbered fields
  that a macro cannot produce.
- A recursive macro writes every arity from one invocation, by moving names
  from the input into an accumulator (or, like std, by peeling them off the
  front).
- A macro can take another macro's name and invoke it once per arity; axum's
  `all_the_tuples!` does this with an initial-segment/last-element shape.
- std stops at 12, serde at 16, axum at 16, Bevy at 15 to 20 depending on the
  trait; past the cap there is no impl, and the diagnostic says so.
- A function-like procedural macro can count: `all_tuples!` and
  `all_tuples_split!` build the invocations from `MIN` and `MAX`, choose the
  spans of the generated names, and report bad input with `compile_error!`.
- Generated impls cost compile time and documentation space, not code size.

## Exercises

1. In what order does `impl_every_prefix!([] A B C)` emit its impls? Then
   predict what `impl_every_prefix!([] A B A)` does, and check it.

   *Hint:* follow the table of steps; the last impl it emits has every name in
   its generic parameters.

2. Write a trait `SumF64` with a method `sum_f64(self) -> f64`, implemented for
   tuples of up to eight elements whose types all convert into `f64`, so that
   `(1u8, 2.5f32, 3i32, 0.25f64).sum_f64()` is `6.75`. Use `all_tuples!`.

   *Hint:* the bound is `Into<f64>`; the body can start from `0.0` and add each
   element with a repetition.

3. Use `all_tuples!` with *four* names per element to implement a trait `Zip`,
   so that `(1, 'x', "s").zip((2.0, true, [3]))` is
   `((1, 2.0), ('x', true), ("s", [3]))`.

   *Hint:* `all_tuples!(impl_zip, 0, 6, A, a, B, b)` passes groups
   `(A0, a0, B0, b0)`; the trait needs a type parameter for the other tuple.

4. Print the thirteen numbers of the 13-tuple above with `{:?}` without writing
   any impl. Find two ways.

   *Hint:* `Debug` is implemented for tuples whose elements are `Debug`,
   including tuples of tuples, and for arrays of any length.

5. Predict the exact invocations that `all_tuples!(show, 1, 2, A, B, C)` passes
   to `show!`, then check with a `show!` macro that prints its input with
   `stringify!`.

   *Hint:* with several names, every element is a parenthesized group with one
   identifier per name.
