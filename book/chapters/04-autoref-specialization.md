# Chapter 4 · Overloading on Bounds: Autoref Specialization

Here is a small wish that every Rust programmer has had at some point. You want
a function, call it `describe`, that turns any value into a line of text for a
log. If the value's type implements `Display`, use that, because `Display` is
meant for people. If it does not, but it implements `Debug`, use `Debug`. And if
it implements neither, print at least the name of its type. Three behaviors,
chosen not by *which type* the value has, as in Chapters 2 and 3, but by *which
traits* its type implements.

In C++ you would reach for overloads constrained by concepts; in Haskell for
overlapping instances. In Rust the honest answer is "you cannot, on stable, with
traits alone". And yet the error-handling crate anyhow does exactly this kind of
thing every day: `anyhow!(e)` keeps the source chain of `e` when `e` is a
`std::error::Error`, and treats `e` as a plain message when it is only
`Display`. clap's `value_parser!(T)` goes further and chooses among seven
different parsers depending on which of seven traits `T` implements. Both work
on stable Rust, with no unstable features and no procedural macros.

The trick they use is called *autoref-based specialization*. It is not
specialization at all: it is method lookup, the ordinary process by which the
compiler decides which `describe` you mean in `x.describe()`, used on purpose.
This chapter takes method lookup apart until the trick is obvious, builds the
three-tier `describe!` from the opening paragraph, reads the real code of anyhow
and clap, and then marks the edges of the technique, which are sharp.

**In this chapter you will learn:**
- why two blanket impls such as `impl<T: Display>` and `impl<T: Debug>` cannot
  coexist
- how the compiler looks up a method: the candidate receiver types, the order in
  which it tries them, and what happens when an impl's bounds do not hold
- how to turn that order into a priority list of implementations, and why the
  result has to be a macro
- how anyhow's `anyhow!` and clap's `value_parser!` use it, read in their source
- why the technique works only on concrete types, never inside generic code
- how to get as many priority levels as you like
- what real specialization looks like on nightly, and why it is not stable

## The wish, and why generics cannot grant it

The direct way to express "use `Display` if there is one, else `Debug`" is two
blanket impls of one trait, one for each bound
(`code/compile_fail/ch04_overlapping_bounds.rs`):

```rust
impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("{self}")
    }
}

impl<T: Debug> Describe for T {
    fn describe(&self) -> String {
        format!("{self:?}")
    }
}
```

Before reading on, decide: does the compiler accept this, and if not, which
line does it complain about? The compiler rejects it:

```text
error[E0119]: conflicting implementations of trait `Describe`
  --> compile_fail/ch04_overlapping_bounds.rs:17:1
   |
11 | impl<T: Display> Describe for T {
   | ------------------------------- first implementation here
...
17 | impl<T: Debug> Describe for T {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation
```

The first label, "first implementation here", points at the `Display` impl; the
second, "conflicting implementation", at the `Debug` impl. Error E0119 means
that the two impls *overlap*: there is at least one type for which both would
apply. The compiler does not need to look far to find one. `i32` implements both
`Display` and `Debug`, so for `i32` the program would contain two different
`describe` methods, and nothing would say which one `42.describe()` calls.

Rust's rule here is strict and simple: for a given trait and a given type, at
most one impl may apply. That rule is called *coherence*, and Chapter 6 is
devoted to it. What matters now is that coherence does not let one impl be
"more specific" than another and win. Your wish, "prefer `Display`", is a
priority between overlapping impls, and Rust's trait system has no priorities.

There is a second obstacle, quieter but just as important. Suppose you gave up
on a trait and wrote a generic function instead:

```rust
fn describe<T: Debug>(x: T) -> String { /* ... */ }
```

Inside the body, the compiler knows exactly one thing about `T`: that it
implements `Debug`. Whether the caller's `T` also implements `Display` is not
something the body can ask. A generic function is checked once, for all `T`
that satisfy its bounds, and only then is it copied for each concrete type
(*monomorphization*). The copies are not checked again. So a generic function
cannot change its behavior depending on traits it did not ask for.

Remember both obstacles. The technique of this chapter gets around the first by
avoiding overlapping impls of *one* trait, and it gets around the second by not
being a generic function at all.

## How the compiler looks up a method

When you write `value.method()`, the compiler has to decide which function
`method` means. Most of the time the answer is so obvious that you never think
about the process. It is worth thinking about now, because the whole trick
lives in its details.

The process starts from the type of the *receiver expression*, the expression
before the dot. Call that type `R`. The compiler then builds a list of candidate
types by dereferencing `R` as many times as it can: `R`, then `*R`, then `**R`,
and so on (for a reference, dereferencing removes one `&`; for a smart pointer
such as `Box`, it uses `Deref`). Then it walks through that list, and for each
candidate type `U` it tries, in this order:

1. `U` itself ("by value"),
2. `&U` ("autoref"),
3. `&mut U` ("mutable autoref").

At each of these steps it collects every method named `method` whose `self`
parameter has exactly that type: inherent methods first, then methods of the
traits that are in scope. A method declared `fn method(&self)` in an impl for
some type `S` has a `self` parameter of type `&S`; a method declared
`fn method(self)` has one of type `S`. An impl whose `where` clause does not
hold for the types at hand is *not a candidate*: it is skipped as if it did not
exist. The first step that yields exactly one method wins, and lookup stops. If
a step yields two methods from two different traits, that is an error: the
compiler reports the ambiguity rather than guessing.

That paragraph is dense, so let's watch it work. The program
`code/examples/ch04_method_lookup_order.rs` declares four traits, all with a
method named `which`, and a small macro that implements one of them for a given
type, making `which` return the name of that type:

```rust
// One trait per reference level, all with a method named `which`.
trait Level0 {
    fn which(&self) -> &'static str;
}
trait Level1 {
    fn which(&self) -> &'static str;
}
trait Level2 {
    fn which(&self) -> &'static str;
}
trait Level3 {
    fn which(&self) -> &'static str;
}

/// `level!(Level2 for &&A)` implements `Level2::which` for `&&A`; the method
/// returns the name of the type it is implemented for.
macro_rules! level {
    ($tr:ident for $ty:ty) => {
        impl $tr for $ty {
            fn which(&self) -> &'static str {
                stringify!($ty)
            }
        }
    };
}
```

Then it defines four probe types. `A` has an impl at every reference level from
zero to three `&`. `B` is missing the level with two `&`. `C` has only the two
lowest levels, and `D` only the lowest:

```rust
struct A; // impls for A, &A, &&A and &&&A
level!(Level0 for A);
level!(Level1 for &A);
level!(Level2 for &&A);
level!(Level3 for &&&A);

struct B; // impls for B, &B and &&&B (no &&B)
level!(Level0 for B);
level!(Level1 for &B);
level!(Level3 for &&&B);

struct C; // impls for C and &C
level!(Level0 for C);
level!(Level1 for &C);

struct D; // an impl for D only
level!(Level0 for D);
```

Every probe is called through the same receiver expression, `&&&value`:

```rust
println!("&&&A -> impl for {}", (&&&A).which());
println!("&&&B -> impl for {}", (&&&B).which());
println!("&&&C -> impl for {}", (&&&C).which());
println!("&&&D -> impl for {}", (&&&D).which());
```

Predict the four lines before you run it. Most people guess that `&&&A` picks
the impl for `&&&A`, since that matches the receiver exactly. Here is what the
program prints:

```text
&&&A -> impl for &&A
&&&B -> impl for &&&B
&&&C -> impl for &C
&&&D -> impl for D
```

The first line surprises nearly everyone. Follow the procedure. The receiver
expression `&&&A` has type `&&&A`, so the first candidate is `U = &&&A`, by
value. Which methods have a `self` parameter of type `&&&A`? A `&self` method
of an impl for `S` has `self: &S`, so we need `&S = &&&A`, that is `S = &&A`.
`Level2` is implemented for `&&A`. One match: lookup stops, and the impl for
`&&A` wins, although an impl for `&&&A` exists.

For `B` there is no impl for `&&B`, so the by-value step finds nothing. The
autoref step tries `&U = &&&&B`, which matches a `&self` method of an impl for
`&&&B`: `Level3`. For `C`, neither of the first two steps finds anything; the
compiler dereferences once, to `U = &&C`, whose by-value step matches an impl
for `&C`. For `D`, it has to dereference twice more before the by-value step
matches the impl for `D` itself.

The rule hiding in these four lines is worth writing down. With a receiver of
type `&&&X` and methods that take `&self`, the impls are tried in this order:

| Step | Self type tried | Matches the impl for |
|---|---|---|
| `U = &&&X`, by value | `&&&X` | `&&X` |
| `U = &&&X`, autoref | `&&&&X` | `&&&X` |
| `U = &&X`, by value | `&&X` | `&X` |
| `U = &X`, by value | `&X` | `X` |

(The autoref steps of the later candidates add nothing new: they repeat impls
already tried.) The order is almost "more `&` first", with one twist at the top:
the impl with one `&` fewer than the receiver comes before the impl that matches
the receiver exactly. Keep the twist in mind; it will explain a detail of clap's
code later in the chapter.

### Impls whose bounds fail are skipped

The second ingredient is the rule that an impl whose `where` clause fails is not
a candidate. The same program has a wrapper `W<T>` and two traits with a method
`pick`. The first trait is implemented for `&W<T>` only when `T: Display`; the
second for every `W<T>`:

```rust
/// A wrapper whose impls have `where` clauses.
struct W<T>(T);

trait IfDisplay {
    fn pick(&self) -> String;
}
trait Otherwise {
    fn pick(&self) -> String;
}

// Applies only when `T: Display`; otherwise it is skipped, not an error.
impl<T: Display> IfDisplay for &W<T> {
    fn pick(&self) -> String {
        format!("Display: {}", self.0)
    }
}
impl<T> Otherwise for W<T> {
    fn pick(&self) -> String {
        "no Display".to_string()
    }
}
```

Called through the receiver `&&W(..)`, the first step looks for impls for
`&W<T>`, which is where `IfDisplay` lives:

```rust
println!("&&W(42)      -> {}", (&&W(42)).pick());
println!("&&W(vec![1]) -> {}", (&&W(vec![1])).pick());
```

```text
&&W(42)      -> Display: 42
&&W(vec![1]) -> no Display
```

For `W(42)`, `i32: Display` holds, so `IfDisplay` is a candidate at the first
step and wins. For `W(vec![1])`, `Vec<i32>: Display` does not hold, so
`IfDisplay` is not a candidate. Notice what did *not* happen: no error about a
missing `Display` impl. The compiler moved on to the next step, then the next,
and found `Otherwise` on the impl for `W<T>`, two steps later.

The shape of the receiver matters as much as the impls. With one `&` fewer, the
fallback is found first:

```rust
// With one `&` fewer, `Otherwise` is found first, at the by-value step.
println!("&W(42)       -> {}", (&W(42)).pick());
```

```text
&W(42)       -> no Display
```

The receiver `&W(42)` has type `&W<i32>`; at the by-value step that matches a
`&self` method of an impl for `W<i32>`, and `Otherwise` is exactly that. The
`Display` impl, on `&W<T>`, would only have been reached at the autoref step.

You now have everything the trick needs: a fixed, predictable order of steps,
and the guarantee that an impl whose bounds fail is silently skipped.

## Building the three tiers

Put the two ingredients together. Give each behavior of `describe` its own
trait, so that no two impls of one trait overlap. Implement each trait for a
different number of references around a wrapper type, so that method lookup
tries them in the order you want. And make each impl require the bound that its
behavior needs, so that lookup skips the tiers that do not apply.

The full program is `code/examples/ch04_describe_tiers.rs`. The wrapper is the
simplest possible struct:

```rust
/// The wrapper that the tiers are implemented for.
pub struct W<T>(pub T);
```

The three tiers are three traits, each with one method called `describe`:

```rust
/// Tier 1: the value implements `Display`.
pub trait ViaDisplay {
    fn describe(&self) -> String;
}
impl<T: Display> ViaDisplay for &W<T> {
    fn describe(&self) -> String {
        format!("Display  {}", self.0)
    }
}

/// Tier 2: the value implements `Debug`.
pub trait ViaDebug {
    fn describe(&self) -> String;
}
impl<T: Debug> ViaDebug for &&W<T> {
    fn describe(&self) -> String {
        format!("Debug    {:?}", self.0)
    }
}

/// Tier 3: anything.
pub trait ViaTypeName {
    fn describe(&self) -> String;
}
impl<T> ViaTypeName for W<T> {
    fn describe(&self) -> String {
        format!("TypeName {}", type_name::<T>())
    }
}
```

The receiver will be `&&W(x)`, of type `&&W<T>`. From the table in the previous
section, its first step matches an impl for `&W<T>`, which is where the
`Display` tier is. The autoref step matches an impl for `&&W<T>`: the `Debug`
tier. One dereference later, the by-value step matches an impl for `W<T>`: the
fallback, which needs no bound at all and therefore always applies.

![Method lookup on the receiver `&&W(x)`: each step tries one tier, and a tier whose bound fails is skipped.](../images/ch04-lookup.svg)

The call itself is wrapped in a macro:

```rust
/// The receiver must be written as `&&W(x)` at the call site, with all three
/// traits in scope: that is why this has to be a macro.
macro_rules! describe {
    ($x:expr) => {{
        #[allow(unused_imports)]
        use $crate::{ViaDebug as _, ViaDisplay as _, ViaTypeName as _};
        (&&$crate::W($x)).describe()
    }};
}
```

Three details of this macro are essential.

- **The receiver is written at the call site.** The priority comes from the
  exact shape `&&W(x)`. A function `fn describe<T>(x: T) -> String` that builds
  the receiver inside its body would be a generic function, and you saw above
  why that cannot work. A macro pastes the receiver into the caller's code,
  where the type of `x` is concrete.
- **All three traits must be in scope.** Trait methods are found only when their
  trait is in scope. The macro imports them with `as _`, which brings the
  traits' methods into scope without binding their names, so they cannot clash
  with anything at the call site.
- **The paths start with `$crate`.** Inside a `macro_rules!` macro, `$crate`
  refers to the crate that defined the macro, so the expansion finds `W` and
  the traits even when the macro is used from another module or another crate.
  This is why the tier traits are `pub`: the expansion must be able to name
  them.

Here are the types to describe. `Point` derives `Debug` but has no `Display`;
`Opaque` has neither:

```rust
/// Implements `Debug` but not `Display`.
#[derive(Debug)]
#[allow(dead_code)] // the fields are only read through `Debug`
struct Point {
    x: i32,
    y: i32,
}

/// Implements neither.
struct Opaque;
```

and here are the calls:

```rust
println!("{}", describe!(42));
println!("{}", describe!("hi"));
println!("{}", describe!(vec![1, 2, 3]));
println!("{}", describe!(Point { x: 1, y: 2 }));
println!("{}", describe!(Opaque));
```

This version compiles. Before looking at the output, decide which tier each
line uses.

```text
Display  42
Display  hi
Debug    [1, 2, 3]
Debug    Point { x: 1, y: 2 }
TypeName ch04_describe_tiers::Opaque
```

`42` and `"hi"` implement `Display`: the first step wins. `Vec<i32>` and
`Point` implement only `Debug`: the first step skips `ViaDisplay`, the second
finds `ViaDebug`. `Opaque` implements neither: both bounded tiers are skipped,
and the fallback prints the type's name. The name comes from
`std::any::type_name`, whose exact output is meant for diagnostics and is not
guaranteed to stay the same across compiler versions; it is shown here as the
pinned compiler prints it.

### When the macro forgets something

Two mistakes are easy to make while building tiers, and both produce
diagnostics worth reading once.

The first is calling the method without the traits in scope. In
`code/compile_fail/ch04_tiers_not_in_scope.rs` the tier lives in a module, and
the caller does not import it:

```rust
pub fn caller() -> String {
    (&&tiers::W(42)).describe()
}
```

```text
error[E0599]: no method named `describe` found for reference `&&W<{integer}>` in the current scope
  --> compile_fail/ch04_tiers_not_in_scope.rs:21:22
   |
10 |         fn describe(&self) -> String;
   |            -------- the method is available for `&&W<{integer}>` here
...
21 |     (&&tiers::W(42)).describe()
   |                      ^^^^^^^^ method not found in `&&W<{integer}>`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `ViaDebug` which provides `describe` is implemented but not in scope; perhaps you want to import it
   |
 4 + use crate::tiers::ViaDebug;
   |
```

Read it from the bottom up. The `help` at the end says exactly what happened:
the trait `ViaDebug` provides `describe` and is implemented for this receiver,
but it is not in scope. The label at line 10, "the method is available for
`&&W<{integer}>` here", points into the module where the method is declared.
(`{integer}` is how the compiler writes "some integer type, not decided yet".)
The main label, "method not found", is the consequence. This is why the macro
imports the traits itself: a user of `describe!` should not have to know they
exist.

The second mistake is putting two tiers at the same level. In
`code/compile_fail/ch04_ambiguous_tiers.rs` the `Debug` tier was meant to go on
`&&W<T>` but went on `&W<T>`, next to the `Display` tier:

```rust
pub trait ViaDebug {
    fn describe(&self) -> String;
}
// Meant to be `&&W<T>`, one level lower.
impl<T: Debug> ViaDebug for &W<T> {
    fn describe(&self) -> String {
        format!("{:?}", self.0)
    }
}

pub fn caller() -> String {
    (&&W(42)).describe()
}
```

```text
error[E0034]: multiple applicable items in scope
  --> compile_fail/ch04_ambiguous_tiers.rs:29:15
   |
29 |     (&&W(42)).describe()
   |               ^^^^^^^^ multiple `describe` found
   |
note: candidate #1 is defined in an impl of the trait `ViaDebug` for the type `&W<T>`
  --> compile_fail/ch04_ambiguous_tiers.rs:23:5
   |
23 |     fn describe(&self) -> String {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: candidate #2 is defined in an impl of the trait `ViaDisplay` for the type `&W<T>`
  --> compile_fail/ch04_ambiguous_tiers.rs:12:5
   |
12 |     fn describe(&self) -> String {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: disambiguate the method for candidate #1
   |
29 -     (&&W(42)).describe()
29 +     ViaDebug::describe(&(&&W(42)))
   |
help: disambiguate the method for candidate #2
   |
29 -     (&&W(42)).describe()
29 +     ViaDisplay::describe(&(&&W(42)))
   |
```

Error E0034, "multiple applicable items in scope", is the compiler refusing to
choose. Both notes point at a `describe` defined "in an impl ... for the type
`&W<T>`": the same step found two candidates, because `i32` satisfies both
bounds. The two `help` suggestions rewrite the call in fully qualified syntax,
`ViaDebug::describe(..)` or `ViaDisplay::describe(..)`, which names the trait
and so picks one explicitly. That is the right fix when the ambiguity is real;
here it is a bug in the tiers, and the fix is to move the `Debug` tier one level
down. The lesson is general: autoref specialization never *chooses* among
candidates found at the same step. Every tier must have a step of its own.

## In the wild: anyhow and clap

Two widely used crates are built on this technique. Reading their code is the
best way to see that the toy above is not a toy.

### anyhow: two kinds of value, two constructors

anyhow's `anyhow!` macro accepts either an error value or a message. When you
pass something that implements `std::error::Error`, the resulting
`anyhow::Error` should keep that error's `source()` chain (and backtrace); when
you pass something that is only `Display + Debug`, such as a string, it should
just store the message. The source file `src/kind.rs` of anyhow 1.0.105 opens
with a long comment that names the technique. Two of its sentences:

```rust
// Since specialization is not stable yet, instead we rely on autoref behavior
// of method resolution to perform tagged dispatch.
// ...
// The ambiguity
// is resolved by AdhocKind requiring an extra autoref so that it has lower
// precedence.
```

The macro arm that handles a single expression, in `src/macros.rs` of the same
version, is:

```rust
    ($err:expr $(,)?) => {
        $crate::__private::must_use({
            use $crate::__private::kind::*;
            let error = match $err {
                error => (&error).anyhow_kind().new(error),
            };
            error
        })
    };
```

Two traits, both with a method `anyhow_kind(&self)`, do the work.
`TraitKind` is implemented for every `E` that converts into `anyhow::Error`
(which is the case for every `std::error::Error + Send + Sync + 'static`), and
`AdhocKind` for every `&T` where `T: Display + Debug + Send + Sync + 'static`.
(A third trait in the same file, `BoxedKind`, is implemented only for
`Box<dyn std::error::Error + Send + Sync>`, which does not implement
`std::error::Error` itself; we leave it aside.)
The receiver is `&error`, of type `&E`. Its first step matches a `&self` method
of an impl for `E`: `TraitKind`. Its autoref step matches an impl for `&E`:
`AdhocKind`. The "extra autoref" in the comment is that second step.

The `match $err { error => ... }` evaluates the macro's argument exactly once
and gives the result a name, `error`, that the rest of the expansion uses twice:
once as the receiver, once as the argument of `new`.

The second half of the trick is what the two methods return. `anyhow_kind` does
not do the work. It returns a value of a unit struct, `Trait` or `Adhoc`, and
each of those structs has an *inherent* method `new` with its own signature and
its own behavior. The choice made by method lookup is turned into a *type*, and
the type then selects the constructor. That is what the comment calls "tagged
dispatch": the returned struct is a tag. You will meet tags again, in a
different role, from Chapter 6 on.

`code/examples/ch04_anyhow_style.rs` reproduces the mechanism with an error type
of our own, `Report`, which keeps the chain of `source()` messages:

```rust
/// Our error type. Like `anyhow::Error`, it does *not* implement
/// `std::error::Error`; if it did, the `From` impl below would overlap with
/// the standard library's `impl<T> From<T> for T`.
#[derive(Debug)]
pub struct Report {
    message: String,
    chain: Vec<String>,
}

impl Report {
    fn from_message(message: impl Display) -> Report {
        Report {
            message: message.to_string(),
            chain: Vec::new(),
        }
    }
}

impl<E: Error> From<E> for Report {
    fn from(error: E) -> Report {
        // Each cause's `source()` is the next cause, until there is none.
        let chain = std::iter::successors(error.source(), |&cause| cause.source())
            .map(ToString::to_string)
            .collect();
        Report {
            message: error.to_string(),
            chain,
        }
    }
}

impl Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)?;
        for cause in &self.chain {
            write!(f, " (caused by: {cause})")?;
        }
        Ok(())
    }
}
```

The comment on `Report` is not decoration. If `Report` implemented
`std::error::Error`, the impl `From<E> for Report` with `E: Error` would also
cover `From<Report> for Report`, and the standard library already provides
`impl<T> From<T> for T`. Exercise 4 asks you to try it. anyhow's `Error`
does not implement `std::error::Error` for the same reason (in anyhow 1.0.105
there is no such impl).

The kinds and the macro follow anyhow closely:

```rust
/// Higher priority: the value converts into a `Report` (it is an `Error`).
pub struct Trait;
pub trait TraitKind: Sized {
    fn report_kind(&self) -> Trait {
        Trait
    }
}
impl<E: Into<Report>> TraitKind for E {}
impl Trait {
    pub fn new(self, error: impl Into<Report>) -> Report {
        error.into()
    }
}

/// Lower priority: it needs one more autoref. Any `Display + Debug` value.
pub struct Adhoc;
pub trait AdhocKind: Sized {
    fn report_kind(&self) -> Adhoc {
        Adhoc
    }
}
impl<T: ?Sized + Display + Debug> AdhocKind for &T {}
impl Adhoc {
    pub fn new(self, message: impl Display) -> Report {
        Report::from_message(message)
    }
}

/// `report!(value)` expands to `(&value).report_kind().new(value)`.
macro_rules! report {
    ($value:expr) => {{
        #[allow(unused_imports)]
        use $crate::{AdhocKind as _, TraitKind as _};
        match $value {
            value => (&value).report_kind().new(value),
        }
    }};
}
```

To see the chain, the example defines an error with a source:

```rust
/// An error with a source.
#[derive(Debug)]
struct ConfigError {
    key: &'static str,
    cause: ParseIntError,
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid value for `{}`", self.key)
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}
```

and calls the macro with four kinds of value:

```rust
let cause = "8o".parse::<u16>().unwrap_err();
println!("{}", report!(ConfigError { key: "port", cause }));
println!("{}", report!("disk almost full"));
println!("{}", report!(format!("{} retries left", 3)));
println!("{}", report!(404));
```

```text
invalid value for `port` (caused by: invalid digit found in string)
disk almost full
3 retries left
404
```

The `ConfigError` took the `Trait` path and kept its cause. The two strings and
the integer are not errors, so `TraitKind`'s bound failed, the first step found
nothing, and the autoref step found `AdhocKind`.

### clap: seven levels

clap's `value_parser!(T)` picks how a command-line argument is parsed into a
`T`. In clap_builder 4.6.10 (`src/builder/value_parser.rs`) the macro is short:

```rust
macro_rules! value_parser {
    ($name:ty) => {{
        use $crate::builder::impl_prelude::*;
        let auto = $crate::builder::_infer_ValueParser_for::<$name>::new();
        (&&&&&&auto).value_parser()
    }};
}
```

`_infer_ValueParser_for<T>` is a struct that carries nothing but the type `T`
(a `PhantomData<T>`). Seven traits, each with a method `value_parser(&self)`,
are implemented for it at seven reference levels, each with a different bound:

| Impl for | Bound on `T` | Parser |
|---|---|---|
| `&&&&&&_infer_ValueParser_for<T>` | `ValueParserFactory` | the type's own factory |
| `&&&&&_infer_ValueParser_for<T>` | `ValueEnum` | the enum's variants |
| `&&&&_infer_ValueParser_for<T>` | `From<OsString>` | from an `OsString` |
| `&&&_infer_ValueParser_for<T>` | `for<'s> From<&'s OsStr>` | from an `&OsStr` |
| `&&_infer_ValueParser_for<T>` | `From<String>` | from a `String` |
| `&_infer_ValueParser_for<T>` | `for<'s> From<&'s str>` | from a `&str` |
| `_infer_ValueParser_for<T>` | `FromStr` | with `str::parse` |

The traits are sealed (each has a private supertrait), so no other crate can add
impls to the tower. (The `for<'s>` in two bounds is a higher-ranked bound: "for
every lifetime `'s`". Chapter 5 meets it in closure signatures, and Chapter 11
shows why Bevy depends on it.)

Now a question to test your understanding of the lookup table. A type that
implements both `ValueParserFactory` and `ValueEnum`: which parser does
`value_parser!` choose? The table above lists the factory first, and it has the
most `&`. But remember the twist.

`code/examples/ch04_value_parser_levels.rs` reproduces the tower with stand-in
traits, so that it can run without clap. The levels are generated by a macro
that takes the references and the bound:

```rust
macro_rules! level {
    ($tr:ident, $label:literal, [$($refs:tt)*], $($bound:tt)+) => {
        pub trait $tr {
            fn value_parser(&self) -> &'static str;
        }
        impl<T> $tr for $($refs)* Infer<T>
        where
            T: $($bound)+
        {
            fn value_parser(&self) -> &'static str {
                $label
            }
        }
    };
}

level!(L6, "ValueParserFactory", [& & & & & &], Factory);
level!(L5, "ValueEnum", [& & & & &], ValueEnum);
level!(L4, "From<OsString>", [& & & &], From<OsString>);
level!(L3, "From<&OsStr>", [& & &], for<'s> From<&'s OsStr>);
level!(L2, "From<String>", [& &], From<String>);
level!(L1, "From<&str>", [&], for<'s> From<&'s str>);
level!(L0, "FromStr", [], FromStr);

macro_rules! value_parser {
    ($t:ty) => {{
        #[allow(unused_imports)]
        use $crate::{L0 as _, L1 as _, L2 as _, L3 as _, L4 as _, L5 as _, L6 as _};
        let auto = $crate::Infer::<$t>(::std::marker::PhantomData);
        (&&&&&&auto).value_parser()
    }};
}
```

The test types are a factory, an enum, and one that is both:

```rust
struct Port; // a factory type
impl Factory for Port {}

struct Color; // a value enum
impl ValueEnum for Color {}

struct Both; // both: which one wins?
impl Factory for Both {}
impl ValueEnum for Both {}
```

```rust
println!("Port    -> {}", value_parser!(Port));
println!("Color   -> {}", value_parser!(Color));
println!("Both    -> {}", value_parser!(Both));
println!("PathBuf -> {}", value_parser!(PathBuf));
println!("String  -> {}", value_parser!(String));
println!("u64     -> {}", value_parser!(u64));
```

```text
Port    -> ValueParserFactory
Color   -> ValueEnum
Both    -> ValueEnum
PathBuf -> From<OsString>
String  -> From<String>
u64     -> FromStr
```

`Both` gets the `ValueEnum` parser. The receiver has six `&`; its first step
matches `&self` methods of impls for five `&`, which is the `ValueEnum` level,
and only its autoref step reaches the factory level with six. Every level below
follows in order: `PathBuf` converts from `OsString`, `String` from `String`,
and `u64` only implements `FromStr`. In practice the twist rarely matters for
clap, since a type is a value enum or has a factory, seldom both. It is a good
reminder that the order comes from the lookup procedure, not from counting
ampersands.

## The limits of the technique

Autoref specialization is clever, and its edges are sharp. Know them before you
build on it.

### It needs a macro

The priority comes from the exact receiver expression and from the tier traits
being in scope. Both must appear at the call site, so the technique always
ends in a macro. You cannot hide it behind a function, and you cannot give it to
users as a trait they implement.

### It sees only concrete types

`code/examples/ch04_generic_limit.rs` uses the three tiers from inside two
generic functions:

```rust
/// Inside this body, all the compiler knows about `T` is `T: Debug`.
fn describe_debug<T: Debug>(x: T) -> String {
    describe!(x)
}

/// And here it knows nothing at all.
fn describe_any<T>(x: T) -> String {
    describe!(x)
}
```

Both are called with the same `&str`:

```rust
println!("direct:          {}", describe!("hi"));
println!("describe_debug:  {}", describe_debug("hi"));
println!("describe_any:    {}", describe_any("hi"));
```

What will the three lines print? `&str` implements `Display`, so it is tempting
to answer "Display" three times.

```text
direct:          Display  hi
describe_debug:  Debug    "hi"
describe_any:    TypeName &str
```

Only the direct call uses the `Display` tier. Inside `describe_debug`, the
compiler looks up `describe` while checking the generic body, once, for all
`T: Debug`. It cannot prove `T: Display` there, so the `Display` tier is not a
candidate, and the `Debug` tier wins. That decision is made before
monomorphization and is never revisited: the copy of `describe_debug` for
`&str` uses the `Debug` tier even though `&str` implements `Display`. Inside
`describe_any`, which knows nothing about `T`, only the fallback applies.

This is the second obstacle from the beginning of the chapter, unchanged. The
technique avoids it only when the call is written where the type is concrete.
In practice that means the macro must be called directly by the code that knows
the type. A library cannot use autoref specialization inside its own generic
functions on behalf of its users.

### It cannot always look inside a type

There is one more surprise, which Chapter 5 shows when it introduces closures:
for a closure tested inside the function that creates it, the compiler does not
yet know what the closure captures when it looks up the method, and the first
tier is chosen even when its bound will later fail. The technique is reliable
for named types and less so for types the compiler is still inferring.

### Its errors mention its internals

When no tier applies, or when tiers collide, the diagnostics talk about the
internal traits, as you saw with E0599 and E0034. That is why anyhow hides its
kind traits with `#[doc(hidden)]` and why clap seals its levels: users should
never see them, except in the rare error.

## Any number of tiers: the autoderef tower

The three-tier `describe!` used both kinds of step, by value and autoref, and
the lookup table showed that their interleaving is slightly irregular. If you
want many tiers in a strictly monotonic order, there is a cleaner arrangement:
let every tier's method take `self` *by value* instead of `&self`.

With `fn tier(self)`, a method of an impl for `S` has a `self` parameter of type
`S` itself. The by-value step for candidate `U` then matches exactly the impl
for `U`, and the autoref step matches the impl for `&U`, which, for a receiver
with the most references, does not exist. Each dereference tries exactly one
tier: with a receiver of type `&&&W`, the impl for `&&&W` comes first, then
`&&W`, then `&W`, then `W`. More `&`, higher priority, with no twist.

There is one catch. Calling a by-value method on a value behind references moves
it out of them, which is allowed only for `Copy` types. So the wrapper in
`code/examples/ch04_autoderef_tiers.rs` holds a reference and is `Copy`:

```rust
/// Holds a reference, so that it is `Copy`: every tier takes `self` by value,
/// and the last tier receives a `W` read out from behind references.
pub struct W<'a, T>(pub &'a T);

impl<T> Clone for W<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for W<'_, T> {}
```

(`Clone` and `Copy` are implemented by hand because `#[derive]` would require
`T: Copy`, which would defeat the purpose.) The four tiers are an error with its
source, `Display`, `Debug`, and the type name:

```rust
pub trait TierError {
    fn tier(self) -> String;
}
impl<T: Error> TierError for &&&W<'_, T> {
    fn tier(self) -> String {
        let cause = self
            .0
            .source()
            .map_or("none".to_string(), ToString::to_string);
        format!("1 Error    {} (source: {cause})", self.0)
    }
}

pub trait TierDisplay {
    fn tier(self) -> String;
}
impl<T: Display> TierDisplay for &&W<'_, T> {
    fn tier(self) -> String {
        format!("2 Display  {}", self.0)
    }
}

pub trait TierDebug {
    fn tier(self) -> String;
}
impl<T: Debug> TierDebug for &W<'_, T> {
    fn tier(self) -> String {
        format!("3 Debug    {:?}", self.0)
    }
}

pub trait TierAny {
    fn tier(self) -> String;
}
impl<T> TierAny for W<'_, T> {
    fn tier(self) -> String {
        format!("4 TypeName {}", type_name::<T>())
    }
}

macro_rules! tier {
    ($x:expr) => {{
        #[allow(unused_imports)]
        use $crate::{TierAny as _, TierDebug as _, TierDisplay as _, TierError as _};
        (&&&$crate::W(&$x)).tier()
    }};
}
```

```rust
let parse_error = "x1".parse::<u8>().unwrap_err();
println!("{}", tier!(parse_error));
println!("{}", tier!(3.5));
println!("{}", tier!(Some(3.5)));
println!("{}", tier!(Opaque));
```

```text
1 Error    invalid digit found in string (source: none)
2 Display  3.5
3 Debug    Some(3.5)
4 TypeName ch04_autoderef_tiers::Opaque
```

A `ParseIntError` is an `Error` (and also `Display` and `Debug`, but the first
tier wins). `3.5` is `Display`, `Some(3.5)` only `Debug`, and `Opaque` nothing.
To add a fifth tier you add one more `&` to the receiver and one more trait.

| Methods take | Receiver `&&&W` tries impls for | Order |
|---|---|---|
| `&self` | `&&W`, `&&&W`, `&W`, `W` | one twist at the top |
| `self` (by value) | `&&&W`, `&&W`, `&W`, `W` | strictly by number of `&` |

The original write-up of the two-level technique is David Tolnay's case study
*Autoref-based stable specialization*; Lukas Kalbertodt's article *Generalized
Autoref-Based Specialization* extends it to more levels. Both are listed in
Appendix F.

Chapter 19 shows a crate that writes the tiers for you, and another that works
inside generic functions, for exact types.

## Real specialization, on nightly

The feature that would make all of this unnecessary is *specialization*: impls
that overlap, where the more specific one wins. It has been available on nightly
Rust for years, in two forms, and is not stable. The following was checked with
`rustc 1.103.0-nightly (2026-12-22)`; it is not compiled by the book's harness,
which uses the stable compiler.

With the full `specialization` feature, the opening wish can be written almost
literally:

```rust
#![feature(specialization)]
use std::fmt::{Debug, Display};

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Debug> Describe for T {
    default fn describe(&self) -> String {
        format!("Debug: {self:?}")
    }
}

impl<T: Debug + Display> Describe for T {
    fn describe(&self) -> String {
        format!("Display: {self}")
    }
}
```

`default fn` marks a method that a more specific impl may override, and the
second impl is more specific because its bounds include the first's. With that
nightly, `7.describe()` returned `Display: 7` and `vec![1, 2].describe()`
returned `Debug: [1, 2]`. But the compiler also warned that "the feature
`specialization` is incomplete and may not be safe to use and/or cause compiler
crashes", and suggested the restricted `min_specialization` instead. Under
`min_specialization`, the same program is rejected with "cannot specialize on
trait `std::fmt::Display`": the restricted form only allows specializing in
ways that are known to be sound, such as a blanket impl overridden for one
concrete type.

Why is it so hard? The short version is lifetimes. The compiler erases
lifetimes before it generates code, so code generation cannot tell apart two
impls that differ only in lifetimes, for example one for `&'static str` and one
for `&'a str`. If such impls could specialize each other, the impl chosen during
type checking and the impl chosen during code generation could differ, and
unsafe code relying on one of them could break. Finding a rule that allows
useful specialization without that hole is the open problem. Check the current
status before relying on either feature; until then, autoref specialization is
the stable approximation.

## Common confusions

- **"Autoref specialization is a kind of specialization."** It only imitates it.
  Nothing overlaps: each tier is a different trait. The choice is made by
  method lookup at the call site, in code where the type is concrete, and it is
  final.
- **"More `&` in the impl means higher priority."** Only for methods that take
  `self` by value. With `&self` methods, the impl with one `&` fewer than the
  receiver is tried first, as clap's tower shows.
- **"A tier whose bound fails is an error."** It is skipped. You get an error
  only if no tier applies (E0599) or if two tiers apply at the same step
  (E0034).
- **"It works in generic code once the function is monomorphized."** Method
  lookup happens when the generic function is checked, against its declared
  bounds, and monomorphization never redoes it.
- **"The tier traits can be private."** The macro's expansion must name them at
  the call site, so they must be public. Hide them from documentation with
  `#[doc(hidden)]`, or seal them so that no one else can implement them, as
  anyhow and clap do.

## Summary

- Two blanket impls of one trait with different bounds overlap (E0119), and Rust
  has no priorities between impls: "prefer `Display`, else `Debug`" cannot be
  written with one trait.
- Method lookup tries candidate receiver types in a fixed order (dereference
  step by step; at each, by value, then `&`, then `&mut`), skips impls whose
  bounds fail, and stops at the first step with one match.
- Autoref specialization puts each behavior in its own trait, implemented at a
  different reference level of a wrapper, and calls it through a receiver with
  enough `&`. The order of the steps becomes the order of the tiers.
- The receiver and the traits must appear at the call site, so the technique is
  always a macro, and it works only where the type is concrete.
- anyhow (`AdhocKind`/`TraitKind`, returning tag structs whose `new` differs)
  and clap (seven sealed levels behind `(&&&&&&auto).value_parser()`) use it in
  production.
- Methods taking `self` by value through a `Copy` wrapper give any number of
  tiers in strict order.
- True specialization exists on nightly (`specialization`,
  `min_specialization`), is incomplete, and is not stable because of soundness
  problems with lifetimes.

## Exercises

1. In `code/examples/ch04_method_lookup_order.rs`, add `level!(Level2 for &&C)`.
   What does `(&&&C).which()` print now? Predict, then run.
   *Hint:* look at the first row of the lookup table: which self type does the
   by-value step of `&&&C` match?
2. Add a fourth tier to `describe!` for types that implement
   `std::error::Error`, above the `Display` tier, printing the error and its
   source. Where must each impl go, and how many `&` does the receiver need now?
   *Hint:* every existing tier moves; use the lookup table for a receiver with
   three `&`.
3. Write a macro `is_copy!(value)` that evaluates to `true` if the value's type
   implements `Copy` and `false` otherwise. Test it on `i32`, `&str`, `String`,
   a tuple and a `Vec`.
   *Hint:* two tiers are enough; borrow the value in the probe so that the macro
   does not move it.
4. Make `Report` in `code/examples/ch04_anyhow_style.rs` implement
   `std::error::Error`. Predict the error, then read it.
   *Hint:* which `From` impl does the standard library provide for every type?
5. `describe_debug` in `code/examples/ch04_generic_limit.rs` uses the `Debug`
   tier for `&str`. List two ways to make a caller with a `&str` get the
   `Display` tier, and say what each costs.
   *Hint:* one changes the function's signature; the other moves the macro.
