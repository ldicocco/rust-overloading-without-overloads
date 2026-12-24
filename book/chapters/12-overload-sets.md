# Chapter 12 · Named Overload Sets

Part I overloaded names through the types of the arguments: `str::find` accepts
a `char`, a `&str` or a closure because each of those types implements one trait.
The meanings of `find` are spread over the argument types, and each type
carries its own. That is the right design when the argument types are the
interesting part. Sometimes, though, you want the other thing, the thing that
C++ and Java programmers mean by overloading: one *name*, defined in one place,
with a short list of signatures that you own.

```text
area(circle)          area(rect)          area(width, height)
```

Rust refuses to let you write three functions called `area` (Chapter 1). In
this chapter we build the next best thing: an *overload set*, a name whose
meanings are chosen at compile time from the tuple of argument types. We write
one by hand first, then with a declarative macro, `overload!`, and a call macro,
`ov!`. Then we do the same for methods, with an attribute macro, `#[overloads]`,
that turns several methods with the same name into one. Along the way we will
meet the limits: what a numeric literal does when several clauses could take
it, what happens when two clauses overlap, and why no other crate can add a
clause to your set.

**In this chapter you will learn:**
- how a zero-sized type with one impl per signature becomes an overload set,
  and how the compiler picks the impl from the tuple of argument types
- how `overload!` and `ov!` generate and call such sets, line by line
- how numeric literals, conversions and missing clauses are resolved, and how
  to read the diagnostics when they are not
- why an overload set is a value that generic code can use, and why it is still
  not a function
- what `#[overloads]` generates for methods and associated functions, and where
  its limits come from
- why another crate cannot add a clause to your set, and how axum and Bevy keep
  their extension points open
- how these sets compare with overloading in C++ and Java

## A name that is a value with impls

Chapter 5 showed that the `Fn` traits take their arguments as one tuple:
`Fn(f64, f64) -> f64` is sugar for `Fn<(f64, f64), Output = f64>`. A closure
that accepts two floats implements the trait at the tuple `(f64, f64)`. If a
single type could implement `Fn` at several tuples, it would be an overloaded
function. Stable Rust does not let you implement the `Fn` traits yourself
(Chapter 18 shows the unstable features that do), but nothing stops us from
declaring a trait with the same shape. The library `overload-lab`
(`code/crates/overload-lab`) has one:

```rust
/// An overload set: a value that can be called with several argument tuples.
///
/// `Args` is the tuple of the argument types, as in the `Fn` traits: a set that
/// accepts `(f64, f64)` implements `Overload<(f64, f64)>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no overload for the arguments `{Args}`",
    label = "no overload of `{Self}` takes these arguments"
)]
pub trait Overload<Args> {
    type Output;
    fn call(&self, args: Args) -> Self::Output;
}
```

Read the trait the way you read `Fn`. `Args` is the tuple of argument types,
`Output` is what the call returns, and `call` takes the arguments as one tuple.
The attribute `#[diagnostic::on_unimplemented]` (Chapter 2) rewrites the error
message when an impl is missing; we will see it at work below.

An overload set is a type that implements `Overload` several times, once per
signature. Each impl is a *clause*. The set itself needs no data, so it is a
unit struct.

### An overload set by hand

Here are two shapes and a set called `area` with three clauses (the full
program is `code/examples/ch12_by_hand.rs`):

```rust
#[derive(Debug)]
struct Circle {
    r: f64,
}

#[derive(Debug)]
struct Rect {
    w: f64,
    h: f64,
}
```

```rust
/// The overload set. It holds no data: it is a name with impls.
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
struct area;

impl Overload<(Circle,)> for area {
    type Output = f64;
    fn call(&self, (c,): (Circle,)) -> f64 {
        std::f64::consts::PI * c.r * c.r
    }
}

impl Overload<(Rect,)> for area {
    type Output = f64;
    fn call(&self, (r,): (Rect,)) -> f64 {
        r.w * r.h
    }
}

impl Overload<(f64, f64)> for area {
    type Output = f64;
    fn call(&self, (w, h): (f64, f64)) -> f64 {
        w * h
    }
}
```

Three details deserve a second look. The struct has a lowercase name, because
it plays the part of a function; `#[allow(non_camel_case_types)]` silences the
lint that would complain. The one-argument clauses use one-element tuples,
written with a trailing comma: `(Circle,)` is a tuple type, `(Circle)` would be
just `Circle`. And the parameter of `call` is a pattern, `(c,): (Circle,)`,
which takes the tuple apart right in the signature, the same way a closure
parameter can.

Calling the set means calling `call` on the value `area` (the expression `area`
is the unit struct's only value) with a tuple:

```rust
println!("{:.3}", area.call((Circle { r: 1.0 },)));
println!("{:.3}", area.call((Rect { w: 2.0, h: 3.0 },)));
println!("{:.3}", area.call((2.0, 5.0)));
```

Before you run it: the third call passes `(2.0, 5.0)`. Float literals have no
fixed type yet (they could be `f32` or `f64`). How does the compiler know which
impl to use, and which type the literals have?

```text
3.142
6.000
10.000
size of `area`: 0 bytes
type of `area`: ch12_by_hand::area
```

The method call `area.call((2.0, 5.0))` asks the compiler to prove
`area: Overload<({float}, {float})>`, where `{float}` stands for "a float whose
type is not decided yet". It looks at the impls of `Overload` for `area`. The
two one-element tuples cannot match a two-element tuple, so only
`Overload<(f64, f64)>` is left, and choosing it decides the literals: they are
`f64`. This is *inference by unique candidate*, which Chapter 6 introduced: when
exactly one impl can apply, the compiler commits to it and learns the types it
was missing from it.

The last two lines of the output show what `area` is at run time: nothing. It
occupies zero bytes and its type is the struct we declared:

```rust
println!("size of `area`: {} bytes", std::mem::size_of_val(&area));
println!("type of `area`: {}", std::any::type_name::<area>());
```

All the work happens during type checking. Each call is compiled to a direct
call of one clause's code, exactly as if the clauses had different names.

What we just built has a name: an **overload set**. It is a small table, kept by
the trait system, from argument tuples to code. The tuple of argument types is
the key of the table, which makes it the *tag* of Chapter 6: the type parameter
that keeps the impls apart. Actix Web uses exactly this tag for its handlers
(Chapter 9).

## `overload!`: the impls, written for you

Writing an impl per clause is mechanical: a header with the tuple of types, an
associated type with the result, a `call` that unpacks the tuple. Mechanical
code is what declarative macros are for. Here is `overload!` from the library:

```rust
/// Define an overload set: a unit struct with one `Overload` impl per clause.
///
/// ```
/// use overload_lab::{ov, overload};
///
/// overload! {
///     pub fn size {
///         (s: &str) -> usize { s.len() }
///         (v: Vec<u8>) -> usize { v.len() }
///         (w: u32, h: u32) -> u32 { w * h }
///     }
/// }
///
/// assert_eq!(ov!(size("abc")), 3);
/// assert_eq!(ov!(size(vec![1, 2])), 2);
/// assert_eq!(ov!(size(3, 4)), 12);
/// ```
#[macro_export]
macro_rules! overload {
    (
        $(#[$meta:meta])*
        $vis:vis fn $name:ident {
            $( ( $($arg:ident : $ty:ty),* $(,)? ) -> $ret:ty $body:block )+
        }
    ) => {
        $(#[$meta])*
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, Default)]
        $vis struct $name;
        $(
            impl $crate::Overload<( $($ty,)* )> for $name {
                type Output = $ret;
                fn call(&self, ( $($arg,)* ): ( $($ty,)* )) -> $ret $body
            }
        )+
    };
}
```

The matcher (the part before `=>`) describes the syntax the macro accepts. It is
not Rust syntax but the macro's own, chosen to look like a function:

- `$(#[$meta:meta])*` collects attributes, such as doc comments, which become
  `#[doc = "..."]` attributes before macros see them.
- `$vis:vis fn $name:ident` reads an optional visibility, the word `fn` (just a
  token here, which the macro requires and ignores) and the name of the set.
- The braces contain the clauses, `$( ... )+`: one or more. Each clause is a
  parenthesized list of arguments, `$($arg:ident : $ty:ty),*`, followed by
  `-> $ret:ty` and a block. Note the *nested* repetition: the outer `$( )+`
  runs once per clause, the inner `$( ),*` once per argument of that clause.

The transcriber (after `=>`) produces the struct once, with the attributes and
four derives (a set is cheap to copy and pass around), and then repeats its
second part once per clause, `$( impl ... )+`. Inside each impl, `$($ty,)*`
rebuilds the tuple of argument types with a trailing comma after every element,
so that a single argument becomes `(T,)` and no arguments become `()`.
`$crate::Overload` names the trait through the crate that defines the macro,
which works wherever the macro is used. The return type is required, even when
it is `()`: the impl needs it for `type Output`.

To call a set we could write `Overload::call(&area, (a, b))`, but the extra
parentheses are noise. The companion macro `ov!` puts them in:

```rust
/// Call an overload set, or an overloaded method, with ordinary-looking syntax.
///
/// | You write              | It expands to                       |
/// |------------------------|-------------------------------------|
/// | `ov!(area(a, b))`      | `Overload::call(&area, (a, b,))`    |
/// | `ov!(shape.scale(k))`  | `shape.scale((k,))`                 |
/// | `ov!(Shape::new(a))`   | `Shape::new((a,))`                  |
/// | `ov!(expr; a, b)`      | `Overload::call(&expr, (a, b,))`    |
#[macro_export]
macro_rules! ov {
    ($recv:ident . $method:ident ( $($a:expr),* $(,)? )) => {
        $recv.$method(( $($a,)* ))
    };
    ($set:ident ( $($a:expr),* $(,)? )) => {
        $crate::Overload::call(&$set, ( $($a,)* ))
    };
    ($head:ident $(:: $tail:ident)+ ( $($a:expr),* $(,)? )) => {
        $head $(:: $tail)+ (( $($a,)* ))
    };
    ($set:expr ; $($a:expr),* $(,)?) => {
        $crate::Overload::call(&$set, ( $($a,)* ))
    };
}
```

A macro tries its arms in order and uses the first one that matches. The first
arm wants `identifier . identifier ( arguments )`, a method call, which we will
need for overloaded methods. The second wants `identifier ( arguments )`, a
call of a set. The third wants a path with at least one `::`, for associated
functions such as `Shape::new`. The fourth, `ov!(expr; a, b)`, accepts any
expression as the set, for the rare case where the set is not a plain name.

Here are two sets written with the macro (`code/examples/ch12_overload_macro.rs`).
The first extends `area` with a fourth clause, a radius given as an `f32`:

```rust
overload! {
    /// `area(circle)`, `area(rect)`, `area(w, h)` or `area(radius)`.
    pub fn area {
        (c: Circle) -> f64 { std::f64::consts::PI * c.r * c.r }
        (r: Rect) -> f64 { r.w * r.h }
        (w: f64, h: f64) -> f64 { w * h }
        (radius: f32) -> f64 { std::f64::consts::PI * f64::from(radius).powi(2) }
    }
}
```

The second shows that clauses may differ in arity, in argument types and in
return type:

```rust
overload! {
    /// Clauses can return different types.
    pub fn describe {
        (n: i32) -> String { format!("int {n}") }
        (s: &str) -> String { format!("str {s:?}") }
        () -> &'static str { "nothing" }
        (n: i32, s: &str) -> (i32, usize) { (n, s.len()) }
    }
}
```

```rust
println!("{:.3}", ov!(area(Circle { r: 1.0 })));
println!("{:.3}", ov!(area(Rect { w: 2.0, h: 3.0 })));
println!("{:.3}", ov!(area(2.0, 5.0)));
println!("{:.3}", ov!(area(1.0)));

println!("{}", ov!(describe(7)));
println!("{}", ov!(describe("seven")));
println!("{}", ov!(describe()));
println!("{:?}", ov!(describe(7, "seven")));
```

Before you run it, look at `ov!(area(1.0))`. Three clauses of `area` take one
argument: `Circle`, `Rect` and `f32`. Which one does the literal `1.0` select?

```text
3.142
6.000
10.000
3.142
int 7
str "seven"
nothing
(7, 5)
```

The fourth line is the area of a circle of radius 1: the `f32` clause. Neither
`Circle` nor `Rect` can be a float, so the `f32` clause is the unique candidate,
and the literal becomes an `f32`. The `describe` lines show the other freedom:
each clause has its own `Output`, so `ov!(describe())` returns a
`&'static str` and `ov!(describe(7, "seven"))` a tuple. The choice is still
made from the arguments alone; the return type comes with the clause.

## How a call finds its clause

Most calls resolve the way `area(2.0, 5.0)` did: the argument types decide, and
exactly one clause fits. The interesting cases are the ones where the argument
types are not fully known when the compiler looks for a clause. Numeric literals
are the common case, and they behave in three different ways.

### One candidate, several candidates, no candidate

The program `code/examples/ch12_literal_resolution.rs` defines three sets:

```rust
overload! {
    /// One integer clause.
    pub fn byte {
        (n: u8) -> String { format!("u8 {n}") }
        (s: &str) -> String { format!("str {s}") }
    }
}

overload! {
    /// Two integer clauses, one of them `i32`.
    pub fn int {
        (n: i32) -> String { format!("i32 {n}") }
        (n: i64) -> String { format!("i64 {n}") }
    }
}

overload! {
    /// Two float clauses.
    pub fn float {
        (x: f32) -> String { format!("f32 {x}") }
        (x: f64) -> String { format!("f64 {x}") }
    }
}
```

```rust
println!("{}", ov!(byte(7)));
println!("{}", ov!(int(7)));
println!("{}", ov!(int(7i64)));
println!("{}", ov!(float(0.5)));
```

Before you run it: `int` has an `i32` clause and an `i64` clause, and `7` fits
both. Is `ov!(int(7))` ambiguous?

```text
u8 7
i32 7
i64 7
f64 0.5
```

It compiles, and picks `i32`. Here is what happens, in order:

1. For `byte(7)`, only one clause takes a number, so the `u8` clause is the
   unique candidate and the literal becomes a `u8`, as with `area(1.0)`.
2. For `int(7)`, two clauses fit. The compiler cannot choose yet, so it
   postpones the question and goes on checking the rest of the function,
   hoping that something else will decide the literal's type.
3. Nothing does. Before giving up, the compiler applies the *literal fallback*:
   an integer literal whose type is still undecided becomes an `i32`, and a
   float literal an `f64`. Now the question has an answer: the `i32` clause.
4. A suffix decides the type from the start: `7i64` selects the `i64` clause.

The fallback explains a diagnostic that surprises everybody the first time
(`code/compile_fail/ch12_literal_fallback.rs`):

```rust
overload! {
    pub fn small {
        (n: u8) -> String { format!("u8 {n}") }
        (n: i64) -> String { format!("i64 {n}") }
    }
}

pub fn caller() -> String {
    ov!(small(7))
}
```

Before you read the error: the set has clauses for `u8` and `i64`, and `7` fits
both. What will the compiler say?

```text
error[E0277]: `small` has no overload for the arguments `(i32,)`
  --> compile_fail/ch12_literal_fallback.rs:15:5
   |
15 |     ov!(small(7))
   |     ^^^^^^^^^^^^^
   |     |
   |     no overload of `small` takes these arguments
   |     required by a bound introduced by this call
   |
```

The message mentions `(i32,)`, a type that appears nowhere in the program.
Two clauses fit the literal, so the compiler postponed the decision; nothing
decided it, so the fallback made it an `i32`; and there is no `i32` clause. The
first line is the message that `on_unimplemented` put on the `Overload` trait:
"`small` has no overload for the arguments `(i32,)`". The first label under the
call, "no overload of `small` takes these arguments", comes from the same
attribute (its `label`), and the second, "required by a bound introduced by this
call", says that the requirement comes from the call. The rest of the diagnostic
(not shown) lists the clauses the set does have, as in the next example, and a
second copy of the same error follows. The fix is a suffix, `7u8` or `7i64`,
which you choose; the compiler will not choose for you between two clauses that
both fit.

When no clause can take the argument at all, the diagnostic lists the clauses
that exist (`code/compile_fail/ch12_no_matching_clause.rs`):

```rust
pub fn caller() -> String {
    ov!(describe(1.5))
}
```

```text
error[E0277]: `describe` has no overload for the arguments `({float},)`
  --> compile_fail/ch12_no_matching_clause.rs:15:5
   |
15 |     ov!(describe(1.5))
   |     ^^^^^^^^^^^^^^^^^^
   |     |
   |     no overload of `describe` takes these arguments
   |     required by a bound introduced by this call
   |
help: the trait `Overload<({float},)>` is not implemented for `describe`
  --> compile_fail/ch12_no_matching_clause.rs:6:1
   |
 6 | / overload! {
 7 | |     pub fn describe {
 8 | |         (n: i32) -> String { format!("int {n}") }
 9 | |         (s: &str) -> String { format!("str {s}") }
10 | |     }
11 | | }
   | |_^
help: `describe` implements trait `Overload<Args>`
  --> compile_fail/ch12_no_matching_clause.rs:6:1
   |
 6 | / overload! {
 7 | |     pub fn describe {
 8 | |         (n: i32) -> String { format!("int {n}") }
 9 | |         (s: &str) -> String { format!("str {s}") }
10 | |     }
11 | | }
   | | ^
   | | |
   | |_`Overload<(&str,)>`
   |   `Overload<(i32,)>`
   = note: this error originates in the macro `ov` which comes from the expansion of the macro `overload` (in Nightly builds, run with -Z macro-backtrace for more info)
```

Read it from the top. The message names the set and the argument tuple,
`({float},)`, with the literal's type still undecided: no clause takes a float
of any type, so no choice of float type could have helped. The first `help`
points at the macro invocation, where the impls are, and says that
`Overload<({float},)>` is not among them. The second `help` lists the impls
that do exist, `Overload<(&str,)>` and `Overload<(i32,)>`: this is the list of
candidates that a C++ compiler prints for a failed overload resolution, and we
get it for free, because each clause is an impl. The last note says the error
happened inside the expansion of `ov!`, at the call site. A second copy of the
same error follows; it is omitted here, as it adds nothing new.

### When the argument itself is undecided

Literals are not the only expressions whose type depends on their context. A
call to `into()` produces "whatever type the context asks for", and an overload
set asks for "whatever type has a clause"
(`code/compile_fail/ch12_ambiguous_argument.rs`):

```rust
overload! {
    pub fn widen {
        (n: i32) -> String { format!("i32 {n}") }
        (n: i64) -> String { format!("i64 {n}") }
    }
}

pub fn caller(byte: u8) -> String {
    ov!(widen(byte.into()))
}
```

```text
error[E0283]: type annotations needed
  --> compile_fail/ch12_ambiguous_argument.rs:16:20
   |
16 |     ov!(widen(byte.into()))
   |                    ^^^^
   |
   = note: the type must implement `From<u8>`
   = note: required for `u8` to implement `Into<_>`
help: try using a fully qualified path to specify the expected types
   |
16 -     ov!(widen(byte.into()))
16 +     ov!(widen(<u8 as Into<T>>::into(byte)))
   |

error[E0283]: type annotations needed
  --> compile_fail/ch12_ambiguous_argument.rs:16:5
   |
16 |     ov!(widen(byte.into()))
   |     ^^^^^^^^^^^^^^^^^^^^^^^
   |     |
   |     cannot infer type for tuple `(_,)`
   |     required by a bound introduced by this call
   |
note: multiple `impl`s satisfying `widen: Overload<(_,)>` found
  --> compile_fail/ch12_ambiguous_argument.rs:8:1
   |
 8 | / overload! {
 9 | |     pub fn widen {
10 | |         (n: i32) -> String { format!("i32 {n}") }
11 | |         (n: i64) -> String { format!("i64 {n}") }
12 | |     }
13 | | }
   | |_^
   = note: this error originates in the macro `ov` which comes from the expansion of the macro `overload` (in Nightly builds, run with -Z macro-backtrace for more info)
```

There are two errors, and they are two views of the same deadlock. The first
points at `into`: the compiler knows that the result implements `From<u8>`, and
`i32` and `i64` both do, so it cannot pick a target. The second points at the
call of the set: "cannot infer type for tuple `(_,)`", and the note explains why
the set cannot decide it either, "multiple `impl`s satisfying
`widen: Overload<(_,)>` found". Each side waits for the other. Unlike a
literal, the result of `into` has no fallback type, so the compiler gives up
with E0283, "type annotations needed". The fix is to name one side:
`ov!(widen(i64::from(byte)))`.

The rule behind all these cases is the one from Chapter 6: the compiler commits
to a clause when exactly one can apply. If several can, it waits for more
information; if none comes, the call is ambiguous (E0283), unless a literal
fallback breaks the tie. If none can, the call is an error (E0277). Unlike C++,
there is no ranking of "better" and "worse" matches, and no implicit conversion
of an argument to make a clause fit.

## Overload sets are values

Because a set is a value of a type, it can go wherever values go: into a
variable, into a struct, into a generic function. A generic function can ask
for the clauses it needs with ordinary bounds (`code/examples/ch12_sets_as_values.rs`):

```rust
/// Any set with a clause for `(A,)` will do.
fn apply_twice<S, A>(set: S, a: A) -> [S::Output; 2]
where
    S: Overload<(A,)>,
    A: Copy,
{
    [set.call((a,)), set.call((a,))]
}
```

`apply_twice` works with any set that has a clause for `(A,)`, and its result
type is that clause's `Output`. A function can also require several clauses:

```rust
/// This function needs two clauses of whatever set it is given.
fn report<S>(set: S, n: i32, s: &str) -> String
where
    S: for<'a> Overload<(&'a str,), Output = String>
        + Overload<(i32,), Output = String>,
{
    format!("{} / {}", set.call((n,)), set.call((s,)))
}
```

The bound on `&str` is *higher-ranked*, `for<'a>`: the set must accept a
string slice of any lifetime, because `report` will pass it a slice whose
lifetime the caller chose. The clause `(s: &str)` written in `overload!` has an
elided lifetime in the impl header, which makes the impl generic over that
lifetime, so it satisfies the bound. (Chapter 11 looks at higher-ranked bounds
closely.)

```rust
println!("{:?}", apply_twice(describe, true));
println!("{}", report(describe, 1, "one"));
println!("{}", report(shout, 2, "two"));

// A set in a variable, and in a closure that `map` can call.
let f = describe;
let words: Vec<String> = ["a", "b"].into_iter().map(|w| ov!(f(w))).collect();
println!("{words:?}");
```

```text
["bool true", "bool true"]
int 1 / str "one"
INT 2! / STR TWO!
["str \"a\"", "str \"b\""]
```

The same function, `report`, works with two different sets, `describe` and
`shout`, because both have the two clauses it asks for. In C++ an overload set
is not a value: you cannot pass "all the overloads of `f`" to a function
template without wrapping them in a lambda. Here the set is a value, and the
whole set travels.

There is one thing a set cannot do: be called with function syntax by code that
expects a function. `["a", "b"].map(describe)` does not compile, because
`describe` implements `Overload`, not `FnMut`. The closure in the last call,
`|w| ov!(f(w))`, is the bridge, and Exercise 3 builds a reusable one.

## Overloaded methods with `#[overloads]`

Free functions are half of the story. The overloads people miss most are
methods: `shape.scale(2.0)` and `shape.scale(2.0, 0.5)`. Two methods with the
same name in one impl block are rejected (E0201, Chapter 1), and `overload!`
cannot help, because a set is a separate value, not a method.

The library's attribute macro `#[overloads]` (from the procedural macro crate
`overload-macros`, re-exported by `overload-lab`) goes on an impl block and lets
you write the clauses as ordinary methods (`code/examples/ch12_overloads_methods.rs`):

```rust
#[overloads]
impl Shape {
    /// Scale both sides by the same factor.
    fn scale(&mut self, k: f64) {
        self.w *= k;
        self.h *= k;
    }

    /// Scale each side by its own factor.
    fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }

    /// Scale to fit inside another shape, keeping the proportions.
    fn scale(&mut self, other: &Shape) {
        let k = (other.w / self.w).min(other.h / self.h);
        self.scale((k,));
    }

    /// Not overloaded: left as it is.
    fn area(&self) -> f64 {
        self.w * self.h
    }
}
```

Three methods are called `scale`, so they become the clauses of one overloaded
method; `area` appears once, so the macro leaves it alone. A caller passes the
arguments of a clause as one tuple, or lets `ov!` add the parentheses:

```rust
let mut s = Shape { w: 1.0, h: 2.0 };
s.scale((3.0,));
println!("{s:?}");
s.scale((2.0, 0.5));
println!("{s:?}");
ov!(s.scale(0.5));
println!("{s:?}");
let frame = Shape { w: 6.0, h: 6.0 };
s.scale((&frame,));
println!("{s:?}, area {}", s.area());
```

```text
Shape { w: 3.0, h: 6.0 }
Shape { w: 6.0, h: 3.0 }
Shape { w: 3.0, h: 1.5 }
Shape { w: 6.0, h: 3.0 }, area 18
```

The third clause calls the first, `self.scale((k,))`: inside the impl block
the overloaded method is an ordinary method, and the clauses may use each other.

### What the attribute writes

An attribute macro receives the tokens of the item it is attached to and
returns new tokens that replace them. Here is what `#[overloads]` produces for
the first two clauses, written out by hand. This program compiles and behaves
like the original (`code/examples/ch12_overloads_expanded.rs`):

```rust
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __overload_Shape_scale<Args> {
    type Output;
    fn __call(&mut self, args: Args) -> Self::Output;
}

impl __overload_Shape_scale<(f64,)> for Shape {
    type Output = ();
    fn __call(&mut self, (k,): (f64,)) -> () {
        self.w *= k;
        self.h *= k;
    }
}

impl __overload_Shape_scale<(f64, f64)> for Shape {
    type Output = ();
    fn __call(&mut self, (kw, kh): (f64, f64)) -> () {
        self.w *= kw;
        self.h *= kh;
    }
}

impl Shape {
    fn scale<__Args>(
        &mut self,
        args: __Args,
    ) -> <Self as __overload_Shape_scale<__Args>>::Output
    where
        Self: __overload_Shape_scale<__Args>,
    {
        <Self as __overload_Shape_scale<__Args>>::__call(self, args)
    }
}
```

There are three parts, and each one is a technique we already know:

1. **A hidden trait per overloaded name**, `__overload_Shape_scale<Args>`,
   named after the type and the method so that two sets never collide. Its
   method `__call` has the receiver of the clauses (`&mut self`) and takes the
   arguments as one tuple, `Args`. This is `Overload`, specialized to one
   method.
2. **One impl per clause**, keyed by the tuple of the clause's argument types,
   with the clause's return type as `Output` and the clause's body as the body
   of `__call`. The parameters become a tuple pattern, `(kw, kh): (f64, f64)`.
3. **One generic method** with the original name, which accepts any `__Args`
   for which `Self` implements the trait, and forwards to the clause. Its
   return type is the projection `<Self as __overload_Shape_scale<__Args>>::Output`,
   so each clause keeps its own return type.

The trait is `pub`, so that a public method can mention it in its `where`
clause, and `#[doc(hidden)]`, so that it does not clutter the documentation. The
real expansion also gives the generic method a doc line listing the accepted
tuples. Chapter 13 shows how the macro takes the impl block apart without any
parsing library.

### Overloaded constructors

A method with no receiver is an associated function, and constructors are the
classic case for overloading. `#[overloads]` handles them the same way: the
hidden trait's `__call` has no receiver, and the generated `new` forwards to it
(`code/examples/ch12_constructors.rs`):

```rust
#[overloads]
impl Color {
    /// Black.
    fn new() -> Color {
        Color { r: 0, g: 0, b: 0 }
    }

    /// A shade of gray.
    fn new(level: u8) -> Color {
        Color {
            r: level,
            g: level,
            b: level,
        }
    }

    /// Red, green and blue.
    fn new(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b }
    }

    /// `#rrggbb`. Panics on malformed input (this is an example).
    fn new(hex: &str) -> Color {
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
        Color {
            r: byte(1),
            g: byte(3),
            b: byte(5),
        }
    }

    /// The average of any number of colors: a generic clause.
    fn new<const N: usize>(colors: [Color; N]) -> Color {
        let avg = |f: fn(&Color) -> u8| {
            let sum: usize = colors.iter().map(|c| usize::from(f(c))).sum();
            u8::try_from(sum / N).expect("an average of bytes fits in a byte")
        };
        Color {
            r: avg(|c| c.r),
            g: avg(|c| c.g),
            b: avg(|c| c.b),
        }
    }
}
```

```rust
let black = Color::new(());
let gray = ov!(Color::new(128));
let orange = ov!(Color::new(255, 136, 0));
let teal = ov!(Color::new("#008080"));
let mix = ov!(Color::new([orange, teal]));
for c in [black, gray, orange, teal, mix] {
    println!("{c:?}");
}
```

```text
Color { r: 0, g: 0, b: 0 }
Color { r: 128, g: 128, b: 128 }
Color { r: 255, g: 136, b: 0 }
Color { r: 0, g: 128, b: 128 }
Color { r: 127, g: 132, b: 64 }
```

`Color::new(())` is the zero-argument clause, called with the empty tuple, and
`ov!(Color::new(128))` uses the path form of `ov!`. The literal `128` selects
the gray clause by unique candidate: `u8` is the only number among the
one-argument clauses.

The last clause is generic: `new<const N: usize>` takes an array of any length.
The macro moves the clause's generic parameters onto its impl, so that clause
becomes `impl<const N: usize> __overload_Color_new<([Color; N],)> for Color`:
one impl that covers every array length.

### Generic clauses and overlap

Moving a clause's generics onto its impl has a consequence. The impls must obey
coherence (Chapter 6): no two may apply to the same tuple. A generic clause
covers many tuples at once, so it can easily cover the tuple of another clause
(`code/compile_fail/ch12_overlapping_generic_clause.rs`):

```rust
#[overloads]
impl Total {
    pub fn add(&mut self, x: f64) {
        self.0 += x;
    }

    pub fn add<T: Into<f64>>(&mut self, x: T) {
        self.0 += x.into();
    }
}
```

Before you read the error: `f64` implements `Into<f64>` (every type converts
into itself). Which call would be ambiguous?

```text
error[E0119]: conflicting implementations of trait `__overload_Total_add<(f64,)>` for type `Total`
 --> compile_fail/ch12_overlapping_generic_clause.rs:9:1
  |
9 | #[overloads]
  | ^^^^^^^^^^^^
  | |
  | first implementation here
  | conflicting implementation for `Total`
  |
  = note: this error originates in the attribute macro `overloads` (in Nightly builds, run with -Z macro-backtrace for more info)
```

None: the error is at the definition, not at a call. The compiler checks the
impls against each other as soon as they exist, finds that the generic impl at
`T = f64` has the same header as the concrete one, and reports E0119,
"conflicting implementations of trait `__overload_Total_add<(f64,)>`". The
message reveals the hidden trait's name, which is useful: it tells you which
method and which tuple are in conflict. Both labels point at `#[overloads]`
rather than at the two methods: the macro built the impl headers out of new
tokens, and a token made by a macro carries the location of the macro call.
Where an error points is the macro author's choice, one token at a time.

The same error can appear when the clauses do not overlap today
(`code/compile_fail/ch12_upstream_generic_clause.rs`):

```rust
#[overloads]
impl Label {
    pub fn set(&mut self, n: u8) {
        self.0 = n.to_string();
    }

    pub fn set<S: AsRef<str>>(&mut self, s: S) {
        self.0 = s.as_ref().to_string();
    }
}
```

```text
error[E0119]: conflicting implementations of trait `__overload_Label_set<(u8,)>` for type `Label`
  --> compile_fail/ch12_upstream_generic_clause.rs:10:1
   |
10 | #[overloads]
   | ^^^^^^^^^^^^
   | |
   | first implementation here
   | conflicting implementation for `Label`
   |
   = note: upstream crates may add a new impl of trait `std::convert::AsRef<str>` for type `u8` in future versions
   = note: this error originates in the attribute macro `overloads` (in Nightly builds, run with -Z macro-backtrace for more info)
```

`u8` does not implement `AsRef<str>`, but both are defined in the standard
library, which could add that impl in a future version without breaking any
rule. Coherence must accept your code only if it stays coherent after such an
addition, so it treats "could implement" as "implements": the note says so,
"upstream crates may add a new impl of trait `std::convert::AsRef<str>` for
type `u8` in future versions". This is the reasoning Chapter 6 called
"upstream crates may add a new impl". A generic clause is safe when its tuple
cannot unify with the others at all: a different arity, or a type constructor
that the other clauses do not use, as in the array clause of `Color::new`.

### What the attribute cannot do

The design has limits, and each comes from the expansion.

**One receiver per name.** All clauses of a name share the trait method
`__call`, so they must have the same receiver. The macro checks it and reports
a mismatch itself, with `compile_error!` (`code/compile_fail/ch12_mixed_receivers.rs`):

```rust
#[overloads]
impl Counter {
    pub fn total(&self) -> u32 {
        self.0
    }

    pub fn total(self, extra: u32) -> u32 {
        self.0 + extra
    }
}
```

```text
error: all overloads of `total` must have the same receiver (`self` here, `&self` in the first)
  --> compile_fail/ch12_mixed_receivers.rs:16:12
   |
16 |     pub fn total(self, extra: u32) -> u32 {
   |            ^^^^^
```

The error has no code, because it does not come from the compiler's rules: the
macro decided that the input is wrong and said why, pointing at the name of the
offending clause.

**No borrowed results tied to `self`.** A clause such as
`fn get(&self) -> &str` becomes `type Output = &str`, and an associated type of
an impl cannot use the lifetime of a `&self` that only exists inside a method
(`code/compile_fail/ch12_borrowed_output.rs`):

```rust
#[overloads]
impl Doc {
    pub fn get(&self) -> &str {
        &self.title
    }

    pub fn get(&self, line: usize) -> &str {
        &self.lines[line]
    }
}
```

```text
error: missing lifetime in associated type
  --> compile_fail/ch12_borrowed_output.rs:15:26
   |
13 | #[overloads]
   |             - you could add a lifetime on the impl block, if the trait or the self type could have one
14 | impl Doc {
15 |     pub fn get(&self) -> &str {
   |                          ^ this lifetime must come from the implemented type
   |
   = note: in the trait the associated type is declared without lifetime parameters, so using a borrowed type for them requires that lifetime to come from the implemented type
```

The note is precise: the trait declares `Output` without lifetime parameters, so
a borrowed `Output` must borrow from the implementing type, and `Doc` has no
lifetime to lend. (The same error follows for the second clause.) A library
that wanted this would give the hidden trait a lifetime parameter, or a generic
associated type `Output<'a>`; ours keeps the expansion simple.

**Inherent impls only, and no `where` clause on the impl block.** The macro
reports both with `compile_error!`. Clauses cannot be `const`, `async`, `unsafe`
or `extern`: those qualifiers do not fit the generated trait method.

## Open or closed?

Who can add a clause to a set? Inside the crate that defines it, anyone: a
clause is an impl. Outside, the orphan rules of Chapter 6 decide, and they say
no. Here a type of our own, `Meters`, tries to join a set that belongs to
another crate; `String` stands in for that set, because any type from another
crate behaves the same way (`code/compile_fail/ch12_closed_to_other_crates.rs`):

```rust
pub struct Meters(pub f64);

// A set from another crate (`String` stands in for it: any foreign type).
impl Overload<(Meters,)> for String {
    type Output = f64;
    fn call(&self, (m,): (Meters,)) -> f64 {
        m.0
    }
}

// Without the tuple, the local type makes the impl legal.
impl Overload<Meters> for String {
    type Output = f64;
    fn call(&self, m: Meters) -> f64 {
        m.0
    }
}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
  --> compile_fail/ch12_closed_to_other_crates.rs:12:1
   |
12 | impl Overload<(Meters,)> for String {
   | ^^^^^-------------------^^^^^------
   |      |                       |
   |      |                       `String` is not defined in the current crate
   |      this is not defined in the current crate because this is a foreign trait
   |
   = note: impl doesn't have any local type before any uncovered type parameters
   = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
   = note: define and implement a trait or new type instead
```

The first impl is rejected and the second is accepted (no error is reported for
it). The labels say that `Overload` is a foreign trait and `String` a foreign
type, and the note gives the rule: an impl of a foreign trait needs a local type
"before any uncovered type parameters". `Meters` is local, but `(Meters,)` is a
tuple, and a tuple is never a local type, whatever it contains. Without the
tuple, `Overload<Meters>`, the local type appears directly and the orphan rule
is satisfied.

So an overload set keyed by tuples is **closed**: its clauses all live in the
crate that defines it. The original paper this book grew out of said that
other crates could extend such a set with clauses for their own types; the
program above shows that they cannot.

This explains a design choice that axum and Bevy share. Neither asks users to
implement the trait that is keyed by tuples. axum implements
`Handler<(M, T1, .., Tn), S>` itself, once per arity; what users implement is
`FromRequestParts<S>` or `FromRequest<S, M>`, whose `Self` type is the
extractor, which is local to the user's crate. Bevy does the same with
`SystemParamFunction` and `SystemParam`. The tuple-keyed trait is closed, and
the per-argument trait is open. Exercise 5 applies the same split to `area`.

Chapter 19 compares this design with that of published crates, one of which swaps
the two sides of the trait and gets a set that is partly open.

## Overload sets, C++ and Java

It helps to put the constructions of this chapter next to the overloading of
the languages that made the word popular. The comparison is about the
mechanism, described in general terms; no foreign code is compiled in this book.

| | C++ and Java overloading | Overload sets in this chapter |
|---|---|---|
| where clauses live | separate declarations with the same name | impls of one trait, for one type |
| choosing a clause | ranking of candidates, implicit conversions | exactly one impl must apply; no conversions |
| ambiguity | an error when no candidate is best | an error when several impls apply |
| return type | chosen with the clause | chosen with the clause (`Output`) |
| who may add clauses | anyone who can declare the name | the crate that owns the set |
| the set as a value | not a value; wrap it in a lambda | a zero-sized value that generic code can use |

The absence of ranking is the deepest difference. C++ will convert an `int` to a
`double` to call an overload, and prefers some conversions to others; Rust
will not convert an argument to make a clause fit. The only "conversions" are
the literal fallbacks to `i32` and `f64`, which decide a type that was not
decided, rather than change one.

## Common confusions

**"`overload!` defines a function."** It defines a unit struct, and a unit
struct name cannot be shadowed by a `let` (`code/compile_fail/ch12_shadowed_set.rs`):

```rust
pub fn caller() {
    let area = 2.0 * 3.0;
    println!("{area:?}");
}
```

```text
error[E0308]: mismatched types
  --> compile_fail/ch12_shadowed_set.rs:14:9
   |
 6 | / overload! {
 7 | |     pub fn area {
 8 | |         (w: f64, h: f64) -> f64 { w * h }
 9 | |     }
10 | | }
   | |_- unit struct defined here
...
14 |       let area = 2.0 * 3.0;
   |           ^^^^   --------- this expression has type `{float}`
   |           |
   |           expected floating-point number, found `area`
   |           `area` is interpreted as a unit struct, not a new binding
   |
help: introduce a new binding instead
   |
14 |     let other_area = 2.0 * 3.0;
   |         ++++++
```

In a `let`, a name that refers to a unit struct is a *pattern* that matches
that struct, not a new variable; the label says so: "`area` is interpreted as a
unit struct, not a new binding". Rename the variable.

- **"Clauses are tried in order."** Order does not matter. Every clause is an
  impl, the compiler considers all of them, and at most one may apply to any
  tuple; overlapping clauses are rejected where they are defined (E0119), not
  where they are called.
- **"An integer literal picks the smallest clause that fits it."** It picks the
  only clause that can take an integer, if there is one; otherwise it falls
  back to `i32`, whatever the clauses are.
- **"A set can be passed where a closure is expected."** It implements
  `Overload`, not the `Fn` traits; wrap it in a closure.
- **"Another crate can add a clause for its own type."** Not to a set keyed by
  tuples: a tuple is never local. Give the argument its own trait instead.

## Summary

- An overload set is a zero-sized type with one `Overload<Args>` impl per
  signature; `Args` is the tuple of argument types, as in the `Fn` traits.
- The compiler picks the clause whose tuple matches the arguments. When exactly
  one can apply, it commits to it and infers any undecided types from it.
- `overload!` writes the struct and the impls from a function-like syntax with a
  nested repetition; `ov!` adds the tuple parentheses at the call site.
- Numeric literals select the only clause that can take them; with several, the
  fallback to `i32` or `f64` breaks the tie, or the call fails with E0277
  naming the fallback type. Conversions with no fallback, such as `into()`,
  make the call ambiguous (E0283).
- A set is a value: generic code can require any clauses it needs, and several
  sets can satisfy the same bounds. It is not a function: wrap it in a closure.
- `#[overloads]` turns methods with the same name into a hidden trait, one impl
  per clause, and one generic method. It supports associated functions and
  generic clauses; it requires one receiver per name and cannot express results
  that borrow from `self`.
- Generic clauses can overlap concrete ones, really (E0119) or potentially
  ("upstream crates may add a new impl").
- Tuple-keyed sets are closed to other crates; openness comes from a
  per-argument trait, which is how axum's extractors and Bevy's system
  parameters stay open.

## Exercises

1. A set has two clauses, `(n: u8)` and `(n: u16)`. Predict what
   `ov!(pick(300))` does, then check it. How do you call the `u16` clause?

   *Hint:* neither clause is the unique candidate for an integer literal; think
   about the fallback.

2. Add a clause to `area` that takes a `&Circle`, so that a caller can compute
   the area without giving up the circle. Does the clause need a lifetime
   parameter?

   *Hint:* the clause `(c: &Circle)` becomes an impl header with an elided
   lifetime; check that `c` is still usable after the call.

3. `["a", "b"].map(describe)` does not compile. Read the error, then write a
   function `as_fn` that takes a set and returns a closure for one argument
   type, so that `["a", "b"].map(as_fn(describe))` works.

   *Hint:* the return type can be `impl Fn(A) -> S::Output` for a set
   `S: Overload<(A,)>`.

4. Put `#[overloads]` on `impl<T> Stack<T>` with two clauses,
   `push(&mut self, item: T)` and `push(&mut self, items: Vec<T>)`. Do the two
   impls overlap? What does `push(vec![1, 2])` do on a `Stack<Vec<u8>>`?

   *Hint:* the impls overlap only if `(T,)` and `(Vec<T>,)` can be the same
   tuple for the same `T`.

5. Make `area` open: let another crate add support for its own shapes without
   touching your crate, while keeping the `(width, height)` clause.

   *Hint:* give single shapes a trait of their own, implemented by `Self`, and
   write one generic clause for every `T` that implements it.
