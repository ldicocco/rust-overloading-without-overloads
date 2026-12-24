# Chapter 3 · Overloading on the Expected Type, and Optional Arguments

Here is a line of Rust that would make a Java programmer uneasy:

```rust
let port: u16 = "8080".parse().unwrap();
```

`parse` takes no argument besides the string. Its behavior depends on what you
want back: change `u16` to `f64`, or to `std::net::IpAddr`, and the same call
runs completely different code, and fails on different inputs. Java cannot
overload a method on its return type alone; C++ cannot either. Rust can, and
the standard library does it everywhere: `parse`, `collect`, `into`, `sum`,
`Default::default`.

This chapter covers two kinds of overloading that look unrelated but rest on the
same mechanism. The first is overloading on the *expected type*: one call, many
results, chosen by what the surrounding code expects. The second is the family
of "optional arguments": `connect("example.org")`, `connect(("example.org",
8080))`, `connect(("example.org", 8080, timeout))`. The second family ends with
a trait implemented for *tuples of argument types*, and that is the doorway to
the rest of the book.

**In this chapter you will learn:**
- how a type parameter that appears only in a function's result lets the caller
  choose the implementation (`parse`, `collect`, `Default`)
- where the expected type comes from: annotations, parameters, return types,
  fields, later uses, turbofish
- how to write a trait of your own that is overloaded only on its result, and a
  practical API built on one (a typed configuration getter)
- how to read the four errors you get when nothing fixes the type: E0282, E0283,
  E0284 and E0790
- how to make arguments optional with `Option`, `impl Into<Option<T>>`, `Default`
  and builders
- how to overload on the number of arguments with one tuple argument, and how
  `std::net::ToSocketAddrs` does it
- why a trait implemented for tuples of argument types is the step from here to
  axum and Bevy

## One call, many results

Start with the calls you already know (`code/examples/ch03_parse_and_collect.rs`).
First, `parse`:

```rust
let a: i32 = "42".parse().unwrap();
let b: f64 = "42".parse().unwrap();
let c: u8 = "42".parse().unwrap();
let d: IpAddr = "10.0.0.42".parse().unwrap();
let e: Result<u8, _> = "420".parse::<u8>();
println!("{a} {b:?} {c} {d} {e:?}");
```

Before you look at the output: `"420".parse::<u8>()` cannot succeed, because a
`u8` holds at most 255. What do you expect the error to say?

```text
42 42.0 42 10.0.0.42 Err(ParseIntError { kind: PosOverflow })
9 words, 8 distinct
initials: tqbfjotld
lengths: {"brown": 5, "dog": 3, "fox": 3, "jumps": 5, "lazy": 4, "over": 4, "quick": 5, "the": 3}
Ok([1, 2, 3])
Err(ParseIntError { kind: InvalidDigit })
0 "" [] (false, None)
```

Five calls to the same method, five different parsers. `"42"` became an `i32`,
an `f64` (printed as `42.0`), a `u8`, and `"10.0.0.42"` an IP address. The last
call failed with `PosOverflow`, an error that only makes sense for a bounded
integer type: the parser that ran knew it was parsing a `u8`.

How? Here is the signature, from `library/core/src/str/mod.rs` in Rust 1.100:

```rust
pub fn parse<F: FromStr>(&self) -> Result<F, F::Err>
```

`F` is a type parameter, and it appears in no argument. Its only appearance is in
the result. So `F` cannot be chosen from the arguments; it is chosen by whatever
the caller does with the result. In `let a: i32 = "42".parse().unwrap();`, the
annotation says the final value is an `i32`, `unwrap` passes that requirement back
to the `Result`, and `F` becomes `i32`. Then the bound `F: FromStr` selects
`impl FromStr for i32`, whose `from_str` is the code that runs. The overload set
is the set of impls of `FromStr`, and the selector is the expected type.

`collect` works the same way, with a different trait:

```rust
fn collect<B: FromIterator<Self::Item>>(self) -> B
```

(from `library/core/src/iter/traits/iterator.rs`). `B` appears only in the result,
so the caller picks the collection:

```rust
let words = "the quick brown fox jumps over the lazy dog";
let as_vec: Vec<&str> = words.split(' ').collect();
let as_set: BTreeSet<&str> = words.split(' ').collect();
let initials: String = words.split(' ').map(|w| &w[..1]).collect();
let lengths: BTreeMap<&str, usize> =
    words.split(' ').map(|w| (w, w.len())).collect();
println!("{} words, {} distinct", as_vec.len(), as_set.len());
println!("initials: {initials}");
println!("lengths: {lengths:?}");
```

```text
9 words, 8 distinct
initials: tqbfjotld
lengths: {"brown": 5, "dog": 3, "fox": 3, "jumps": 5, "lazy": 4, "over": 4, "quick": 5, "the": 3}
```

The same iterator of words was collected into a `Vec` (nine words), a
`BTreeSet` (eight: "the" appears twice), a `String` (by concatenating the first
letters) and a `BTreeMap` from words to lengths. Each target type has its own impl
of `FromIterator`, and each impl is a different algorithm.

The most surprising member of this set collects an iterator of `Result`s:

```rust
let good: Result<Vec<i32>, ParseIntError> =
    "1 2 3".split(' ').map(str::parse).collect();
let bad: Result<Vec<i32>, ParseIntError> =
    "1 x 3".split(' ').map(str::parse).collect();
println!("{good:?}");
println!("{bad:?}");
```

```text
Ok([1, 2, 3])
Err(ParseIntError { kind: InvalidDigit })
```

`Result<Vec<i32>, ParseIntError>` implements `FromIterator<Result<i32,
ParseIntError>>`: it collects the `Ok` values into the vector and stops at the
first `Err`, which becomes the result. One annotation turns "a list of results"
into "a result of a list". No method was called for that; the expected type chose
the impl.

The last group needs no argument at all:

```rust
let n: u32 = Default::default();
let s: String = Default::default();
let v: Vec<char> = Default::default();
let t: (bool, Option<u8>) = Default::default();
println!("{n:?} {s:?} {v:?} {t:?}");
```

```text
0 "" [] (false, None)
```

`Default::default()` is a trait function with no parameters whatsoever. Which
`default` runs is decided entirely by the annotation on the left. Note also the
last one, `t`: the default of a tuple is the tuple of the defaults, because the
standard library implements `Default` for tuples whose elements implement it.
We will build an impl like that ourselves in a moment.

## Where the expected type comes from

An annotation on a `let` is the most visible way to say what you expect, but it
is far from the only one. Here are seven, in one program
(`code/examples/ch03_expected_type.rs`):

```rust
// 1. A `let` annotation.
let a: u64 = "7".parse().unwrap();

// 2. A function parameter: `square` takes an f64.
let b = square("1.5".parse().unwrap());

// 3. A return type (inside `parse_port`).
let c = parse_port("8080");

// 4. A struct field.
let config = Config {
    retries: "3".parse().unwrap(),
};

// 5. A later use: the first `insert` fixes the element type.
let mut seen = BTreeSet::new();
seen.insert('x');

// 6. A turbofish on the method itself.
let d = "0.25".parse::<f32>().unwrap();

// 7. A partial annotation: `Vec<_>` fixes the collection, not the item.
let e: Vec<_> = (1..=3).map(|i| i * 10).collect();

println!("{a} {b} {c:?} {} {seen:?} {d} {e:?}", config.retries);
```

Try to predict the printed types before you run it. What is `b`? What is the
element type of `e`?

```text
7 2.25 Some(8080) 3 {'x'} 0.25 [10, 20, 30]
```

Taking them one at a time:

1. **An annotation**: `a: u64`.
2. **A parameter**: `square` takes an `f64`, so the argument expression
   `"1.5".parse().unwrap()` is expected to produce an `f64`, and `b` is
   `square`'s result, `2.25`.
3. **A return type**: inside `parse_port`, `s.parse().ok()` is in return
   position, and the function returns `Option<u16>`.
4. **A field**: `Config { retries: ... }` expects a `u32` because the field is
   declared as one.
5. **A later use**: `BTreeSet::new()` creates a set of an element type not yet
   known; the next line inserts a `char`, which settles it. Inference does not
   go only from left to right or from top to bottom; it collects constraints from
   the whole function body.
6. **A turbofish**: `parse::<f32>()` sets the type parameter of the method
   directly.
7. **A partial annotation**: `Vec<_>` says "a vector", and `_` asks the compiler
   to infer the element type, here from the closure (`i * 10` on a range of
   `i32`s).

All seven feed the same machinery. The compiler gives each unknown type an
*inference variable*, records every constraint the code places on it (it must
equal `u64`; it must be the parameter type of `square`; it must implement
`FromStr`), and solves them together. A trait bound like `F: FromStr` is not
solved by picking an impl right away; it waits until enough is known about `F`.

### Watching the compiler solve one line

It helps to slow one line down and watch the constraints accumulate. Here is a
simplified trace of `let a: i32 = "42".parse().unwrap();`, with `?F` for the
inference variable the compiler creates for `parse`'s type parameter (this is a
model of what happens, not compiler output):

```text
step  expression           what the compiler learns
1     "42".parse()         its type is Result<?F, <?F as FromStr>::Err>
                           and ?F must implement FromStr
2     ... .unwrap()        its type is ?F
                           and <?F as FromStr>::Err must implement Debug
3     let a: i32 = ...     ?F = i32
4     ?F: FromStr          i32: FromStr holds: impl FromStr for i32
5     <?F as FromStr>::Err is ParseIntError, which implements Debug
```

Two things are worth noticing. The obligation "`?F` must implement `FromStr`" is
recorded at step 1 but can only be checked at step 4, after the annotation has
fixed `?F`; obligations wait for the types they mention. And the choice of impl
at step 4 is what decides which parser runs: nothing at run time looks at the
type. Remove the annotation, and step 3 never happens; steps 4 and 5 are then
stuck on an unknown type, which is the situation of the errors later in this
chapter.

## A trait of your own, overloaded on its result

Nothing about this is special to the standard library. Here is a trait whose
only method has no parameters, so the result is the only thing that can select
the impl (`code/examples/ch03_zero.rs`):

```rust
/// A value to start a sum from.
trait Zero {
    fn zero() -> Self;
}

impl Zero for i32 {
    fn zero() -> i32 {
        0
    }
}

impl Zero for f64 {
    fn zero() -> f64 {
        0.0
    }
}

impl Zero for String {
    fn zero() -> String {
        String::new()
    }
}

/// A pair of zeros is a zero: the impl for a tuple uses the impls for its parts.
impl<A: Zero, B: Zero> Zero for (A, B) {
    fn zero() -> (A, B) {
        (A::zero(), B::zero())
    }
}
```

The last impl is the interesting one. It does not implement `Zero` for one type
but for every pair `(A, B)` whose parts implement `Zero`, and its body asks each
part for its own zero. The impl for a tuple is built from the impls for its
elements; you will see that construction many times in this book, because it is
how frameworks deal with "several arguments of different types".

A generic function can use `zero()` as the starting point of a sum:

```rust
fn total<T: Zero + Add<Output = T> + Clone>(items: &[T]) -> T {
    items.iter().cloned().fold(T::zero(), |acc, x| acc + x)
}
```

```rust
let pair: (i32, String) = Zero::zero();
println!("{pair:?}");
println!("{}", total(&[1, 2, 3]));
println!("{}", total(&[0.5, 0.25]));
println!("{}", total::<i32>(&[]));
```

```text
(0, "")
6
0.75
0
```

The first call asks for a zero of type `(i32, String)`: the pair impl runs and
calls the `i32` and `String` impls. In `total`, `T::zero()` is resolved per copy
of the function: in `total::<i32>` it calls the `i32` impl, in `total::<f64>` the
`f64` impl. The last call needs a turbofish, `total::<i32>(&[])`: an empty array
literal says nothing about its element type, so nothing else could choose `T`.

## A result-overloaded API of your own

`Zero` is a toy. Here is a design you might put in a real program: a
configuration file of `key = value` lines, and one method, `get`, that returns
whatever type the caller asks for. The text of an entry is interpreted
differently depending on that type: as a port number, a flag, a list. The trait
says how each type reads itself from the raw text, which may be missing
(`code/examples/ch03_typed_config.rs`):

```rust
/// A type that can be read from the raw text of a configuration entry.
/// `None` means the entry is missing.
trait FromConfig: Sized {
    fn from_config(key: &str, raw: Option<&str>) -> Result<Self, String>;
}

impl FromConfig for u16 {
    fn from_config(key: &str, raw: Option<&str>) -> Result<u16, String> {
        let raw = raw.ok_or_else(|| format!("missing `{key}`"))?;
        raw.parse()
            .map_err(|_| format!("`{key}`: {raw:?} is not a port number"))
    }
}

impl FromConfig for String {
    fn from_config(key: &str, raw: Option<&str>) -> Result<String, String> {
        raw.map(str::to_string)
            .ok_or_else(|| format!("missing `{key}`"))
    }
}

impl FromConfig for bool {
    fn from_config(key: &str, raw: Option<&str>) -> Result<bool, String> {
        match raw {
            Some("yes" | "true" | "on") => Ok(true),
            Some("no" | "false" | "off") | None => Ok(false),
            Some(other) => Err(format!("`{key}`: {other:?} is not yes or no")),
        }
    }
}

/// A comma-separated list.
impl FromConfig for Vec<String> {
    fn from_config(_key: &str, raw: Option<&str>) -> Result<Self, String> {
        let raw = raw.unwrap_or("");
        Ok(raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect())
    }
}

/// An optional entry: missing is fine, malformed is still an error. The impl
/// for `Option<T>` is built from the impl for `T`.
impl<T: FromConfig> FromConfig for Option<T> {
    fn from_config(key: &str, raw: Option<&str>) -> Result<Self, String> {
        match raw {
            None => Ok(None),
            Some(_) => T::from_config(key, raw).map(Some),
        }
    }
}
```

Each impl has its own rules. A `u16` must be present and numeric. A `bool`
accepts `yes`, `on` and `true`, and treats a missing entry as `false`. A
`Vec<String>` splits on commas. The last impl is the tuple trick of `Zero` in
another form: `Option<T>` is readable whenever `T` is, and its impl uses `T`'s,
adding one rule, "missing is not an error". The getter is generic only in its
result:

```rust
struct Config {
    entries: BTreeMap<String, String>,
}

impl Config {
    fn parse(text: &str) -> Config {
        let entries = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
            .collect();
        Config { entries }
    }

    /// One method, many result types.
    fn get<T: FromConfig>(&self, key: &str) -> Result<T, String> {
        T::from_config(key, self.entries.get(key).map(String::as_str))
    }
}
```

And the calls read like a dynamically typed configuration API, with the
difference that every type is checked at compile time:

```rust
let config =
    Config::parse("port = 8080\nname = notes\nverbose = yes\ntags = a, b, c");

let port: u16 = config.get("port").unwrap();
let name: String = config.get("name").unwrap();
let verbose: bool = config.get("verbose").unwrap();
let tags: Vec<String> = config.get("tags").unwrap();
let timeout: Option<u16> = config.get("timeout").unwrap();
println!("{port} {name} {verbose} {tags:?} {timeout:?}");

println!("{:?}", config.get::<u16>("name"));
println!("{:?}", config.get::<u16>("timeout"));
println!("{:?}", config.get::<Option<u16>>("name"));
```

```text
8080 notes true ["a", "b", "c"] None
Err("`name`: \"notes\" is not a port number")
Err("missing `timeout`")
Err("`name`: \"notes\" is not a port number")
```

The first line shows five types read from one map. The other three show the
impls disagreeing about the same data: `name` is a fine `String` but not a `u16`;
a missing `timeout` is an error for `u16` but `None` for `Option<u16>`; and an
`Option<u16>` still rejects a present but malformed entry, because its impl
delegates to `u16`'s. The behavior is chosen by the type the caller wrote, through
the impl the compiler selected.

Database libraries are built on this design. In sqlx-core 0.9.1
(`src/row.rs`), `Row::get` is declared as `fn get<'r, T, I>(&'r self, index: I)
-> T` with the bounds `I: ColumnIndex<Self>` and `T: Decode<'r,
Self::Database> + Type<Self::Database>`. The result type selects an impl of
`Decode`, and `src/decode.rs` implements `Decode` for `Option<T>` whenever `T`
has an impl, exactly like our `FromConfig`. The *index* is overloaded as well:
`ColumnIndex` is implemented for `usize`, a column position, and (for example for
`AnyRow`) for `&str`, a column name. One method, overloaded on an argument and on
its result at the same time.

## When nothing says which type

What if no source of information exists at all? Then the compiler stops and
asks. The error codes differ depending on exactly what it could not decide, and
it is worth learning to tell them apart, because you will meet all four.

### E0282: a type parameter nobody determines

The simplest case does not even involve a trait
(`code/compile_fail/ch03_cannot_infer.rs`):

```rust
pub fn caller() -> usize {
    let items = Vec::new();
    items.len()
}
```

```text
error[E0282]: type annotations needed for `Vec<_>`
 --> compile_fail/ch03_cannot_infer.rs:6:9
  |
6 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
  |
help: consider giving `items` an explicit type, where the type for type parameter `T` is specified
  |
6 |     let items: Vec<T> = Vec::new();
  |              ++++++++
```

E0282, "type annotations needed for `Vec<_>`". The caret is under the variable
`items`, and the dashes under `Vec::new()` say "type must be known at this point".
The help proposes `let items: Vec<T>`, where you replace `T` with the element type
you want. Nothing in the function puts an element into the vector, so the element
type is undetermined. That `items.len()` would work the same for any element
type does not help: every type in a function body must be known by the end of
type checking, and without the call to `len` the error would be the same.

### E0283: a trait bound with an unknown type

Now the overloading case (`code/compile_fail/ch03_ambiguous_collect.rs`):

```rust
pub fn caller() {
    let words = "the quick brown fox".split(' ').collect();
    println!("{words:?}");
}
```

```text
error[E0283]: type annotations needed
    --> compile_fail/ch03_ambiguous_collect.rs:6:9
     |
   6 |     let words = "the quick brown fox".split(' ').collect();
     |         ^^^^^                                    ------- type must be known at this point
     |
     = note: the type must implement `FromIterator<&str>`
note: required by a bound in `collect`
    --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:19
     |
  42 | pub const trait Iterator {
...
2073 |     fn collect<B: FromIterator<Self::Item>>(self) -> B
     |                   ^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `Iterator::collect`
help: consider giving `words` an explicit type
     |
   6 |     let words: Vec<_> = "the quick brown fox".split(' ').collect();
     |              ++++++++
```

E0283, also "type annotations needed", but with a note E0282 did not have: "the
type must implement `FromIterator<&str>`". The compiler is saying: I know a
constraint on the type of `words` (it must implement `FromIterator<&str>`), but
many types satisfy it, and nothing tells me which one you mean. `println!("{words:?}")`
does not help: it adds "must implement `Debug`", which `Vec`, `BTreeSet`,
`String` and many others all do. The `note` then shows where the bound comes
from, the signature of `collect` in the standard library (line 2087), and the
help suggests the most common answer, `Vec<_>`.

Above the signature, the note quotes line 42, `pub const trait Iterator {`, and
the `...` between them stands for the lines it skips: when the bound is on a
method, rustc also shows the header of the trait or `impl` block that contains
the method. (The `const` in that header is an unstable feature that the standard
library uses internally; for your code, `Iterator` is an ordinary trait.) The
path at the top of the note, `/rustc/0ef1bc38.../library/core/...`, is how rustc
refers to the standard library's sources; the commit hash identifies the exact
compiler. (The book's harness writes these paths in this portable form; on your
machine, with the `rust-src` component installed, they point into your local
toolchain.)

### E0284: an associated type with an unknown type

`parse` gives a third code (`code/compile_fail/ch03_parse_unknown.rs`):

```rust
pub fn caller() {
    let n = "42".parse().unwrap();
    println!("{n}");
}
```

```text
error[E0284]: type annotations needed
    --> compile_fail/ch03_parse_unknown.rs:6:9
     |
   6 |     let n = "42".parse().unwrap();
     |         ^        ----- type must be known at this point
     |
     = note: cannot satisfy `<_ as FromStr>::Err == _`
     = note: the type must also implement `FromStr`
note: required by a bound in `core::str::<impl str>::parse`
    --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/str/mod.rs:2776:21
     |
 131 | impl str {
...
2776 |     pub fn parse<F: FromStr>(&self) -> Result<F, F::Err> {
     |                     ^^^^^^^ required by this bound in `core::str::<impl str>::parse`
help: consider giving `n` an explicit type
     |
   6 |     let n: /* Type */ = "42".parse().unwrap();
     |          ++++++++++++
```

E0284. The first note is the unusual part: "cannot satisfy `<_ as
FromStr>::Err == _`". Recall that `parse` returns `Result<F, F::Err>`. Calling
`.unwrap()` needs to know the error type, which is an *associated type* of the
unknown `F`. The compiler got stuck on that projection first, and reports it,
with a second note adding that "the type must also implement `FromStr`". The
third note has the shape of the one in E0283: the bound `F: FromStr` in the
signature of `parse` (line 2776), below the header of the block that contains
it, `impl str {` (line 131). `parse` is an inherent method of `str`, which is
why rustc names it `core::str::<impl str>::parse`. The cause is the same as for
E0283: nothing says what `n` is. `println!("{n}")` only requires `Display`,
which `i32`, `f64`, `u8` and `IpAddr` all implement.

### E0790: a trait function with no `Self` at all

Finally, `Default::default()` with nothing to go on
(`code/compile_fail/ch03_default_unknown.rs`):

```rust
pub fn caller() {
    let value = Default::default();
    println!("{value:?}");
}
```

```text
error[E0790]: cannot call associated function on trait without specifying the corresponding `impl` type
 --> compile_fail/ch03_default_unknown.rs:6:17
  |
6 |     let value = Default::default();
  |                 ^^^^^^^^^^^^^^^^^^ cannot call associated function of trait
  |
help: use a fully-qualified path to a specific available implementation
  |
6 |     let value = </* self type */ as Default>::default();
  |                 +++++++++++++++++++        +
```

E0790, "cannot call associated function on trait without specifying the
corresponding `impl` type". This one is about the call itself, not about its
result: `Default::default` names a function of a trait, and a trait's function
only exists once you say which type's impl you mean. The caret, under the whole
call, says "cannot call associated function of trait". The help shows the fully
qualified form from Chapter 1, `<Type as Default>::default()`, with a
placeholder for the type.

### What the four have in common

All four diagnostics have nearly the same shape: a caret under the thing whose
type is unknown, a label "type must be known at this point" under the expression
that needed it (E0790 has no such label: the call itself is what needs the
type), and a help that offers an annotation. They differ in what exactly was
unknown: a plain type parameter (E0282), the type in a trait bound (E0283), an
associated type (E0284), or the `Self` type of a trait function (E0790). The fix
is the same in every case: add information from one of the seven sources above.

### Where to put the information

Since every fix is "say the type somewhere", it is worth having a habit about
where. Three rules of thumb cover most code.

- **Annotate the binding when the value matters by itself.** `let port: u16 =
  ...parse()?` documents what the variable is, for the reader as much as for the
  compiler. If the variable lives long or is used in several places, this is the
  right spot.
- **Use a turbofish inside a chain.** In `lines.map(str::parse::<u32>)` or
  `words.iter().collect::<BTreeSet<_>>().len()`, there is no binding to annotate,
  and the turbofish sits next to the call whose type parameter it sets.
- **Let the context do it when the context is a signature.** A parameter type,
  a return type or a field type is already written down and already checked;
  relying on it costs nothing and cannot drift. That is why
  `Config { retries: "3".parse().unwrap() }` and `parse_port` in
  `code/examples/ch03_expected_type.rs` needed no annotation at all.

The partial annotation `Vec<_>` is the useful middle ground for `collect`: it
picks the collection, which only you know, and leaves the element type, which the
iterator already knows, to the compiler. What you should avoid is relying on a
distant use to fix a type: inference will accept it, but a reader has to find
that use to know what the variable is, and a later edit that removes the use
turns into one of the errors above in a place that has nothing to do with the
edit.

## Optional arguments

The second half of this chapter turns to arguments that callers may leave out.
Rust has no default values for parameters, and no way to call a function with
fewer arguments than it declares. What it has is several ways of making "leaving
out" cheap to write.

### `Option` parameters

The plainest way is an `Option` for each optional argument
(`code/examples/ch03_optional_args.rs`):

```rust
fn connect(host: &str, port: Option<u16>, timeout: Option<Duration>) -> String {
    let port = port.unwrap_or(80);
    let timeout = timeout.unwrap_or(Duration::from_secs(30));
    format!("{host}:{port} (timeout {timeout:?})")
}
```

Callers pass `None` for "use the default" and `Some(..)` for a value. It is
explicit and honest, and it is noisy: `connect("example.org", Some(8080), None)`.

### `impl Into<Option<T>>`: dropping the `Some`

A small trick removes the `Some`:

```rust
fn connect2(
    host: &str,
    port: impl Into<Option<u16>>,
    timeout: impl Into<Option<Duration>>,
) -> String {
    connect(host, port.into(), timeout.into())
}
```

```rust
println!("{}", connect("example.org", None, None));
println!("{}", connect("example.org", Some(8080), None));

println!("{}", connect2("example.org", None, None));
println!("{}", connect2("example.org", 8080, None));
println!("{}", connect2("example.org", 8080, Duration::from_secs(5)));
println!(
    "{}",
    connect2("example.org", Some(8443), Some(Duration::from_millis(250)))
);
```

```text
example.org:80 (timeout 30s)
example.org:8080 (timeout 30s)
example.org:80 (timeout 30s)
example.org:8080 (timeout 30s)
example.org:8080 (timeout 5s)
example.org:8443 (timeout 250ms)
```

`connect2` accepts `8080`, `Some(8443)` and `None` for the same parameter. It
works because of two impls in the standard library. `impl<T> From<T> for
Option<T>` (stable since Rust 1.12) converts a plain value into `Some(value)`, and
the blanket `impl<T> From<T> for T` converts an `Option` into itself. Through the
blanket impl that makes every `From` usable as an `Into`, both become
`Into<Option<u16>>`. Two impls, two meanings of one parameter: an overload set,
again.

There is a puzzle hidden in `connect2("example.org", None, None)`. A bare `None`
has type `Option<?>`: an option of *something*. How does the compiler find out
what? It needs `Option<?>: Into<Option<u16>>`. Of the two impls, the first would
require `Option<u16>` to be `Option<Option<?>>`, which is impossible; only the
second can apply, and it says `?` is `u16`. When exactly one impl can possibly
apply, the compiler uses it to fill in the unknown type. This rule, *inference
by unique candidate*, is the same one that gave the closure its parameter type
in Chapter 2, and it is the rule that the frameworks of Part III rely on most.
Chapter 6 makes it precise.

### Named defaults: `Default` and struct update syntax

When there are many optional settings, positional arguments stop being readable
whatever their types. The usual Rust answer is a struct of options with a
`Default` impl (`code/examples/ch03_defaults_and_builders.rs`):

```rust
#[derive(Debug, Clone)]
struct ConnectOptions {
    port: u16,
    timeout: Duration,
    retries: u32,
    tls: bool,
}

impl Default for ConnectOptions {
    fn default() -> Self {
        ConnectOptions {
            port: 80,
            timeout: Duration::from_secs(30),
            retries: 3,
            tls: false,
        }
    }
}

fn connect(host: &str, options: ConnectOptions) -> String {
    let ConnectOptions {
        port,
        timeout,
        retries,
        tls,
    } = options;
    let scheme = if tls { "https" } else { "http" };
    format!("{scheme}://{host}:{port} (timeout {timeout:?}, {retries} retries)")
}
```

Callers then spell out only what differs from the defaults, with *struct update
syntax*, `..Default::default()`, which takes every field not written explicitly
from another value of the same type. Notice that `Default::default()` in that
position needs no annotation: the struct expression expects a `ConnectOptions`,
so the expected type picks the impl, exactly as in the first half of the
chapter.

### Builders

The other common answer is a *builder*: a value that collects settings through
methods that each return the builder, ending with a method that does the work:

```rust
struct Connect {
    host: String,
    options: ConnectOptions,
}

impl Connect {
    fn to(host: &str) -> Connect {
        Connect {
            host: host.to_string(),
            options: ConnectOptions::default(),
        }
    }
    fn port(mut self, port: u16) -> Connect {
        self.options.port = port;
        self
    }
    fn tls(mut self) -> Connect {
        self.options.tls = true;
        self.options.port = 443;
        self
    }
    fn run(self) -> String {
        connect(&self.host, self.options)
    }
}
```

```rust
println!("{}", connect("example.org", ConnectOptions::default()));
println!(
    "{}",
    connect(
        "example.org",
        ConnectOptions {
            port: 8080,
            ..Default::default()
        }
    )
);
println!(
    "{}",
    connect(
        "example.org",
        ConnectOptions {
            retries: 0,
            tls: true,
            ..Default::default()
        }
    )
);

println!("{}", Connect::to("example.org").run());
println!("{}", Connect::to("example.org").tls().run());
println!("{}", Connect::to("example.org").port(8080).run());
```

```text
http://example.org:80 (timeout 30s, 3 retries)
http://example.org:8080 (timeout 30s, 3 retries)
https://example.org:80 (timeout 30s, 0 retries)
http://example.org:80 (timeout 30s, 3 retries)
https://example.org:443 (timeout 30s, 3 retries)
http://example.org:8080 (timeout 30s, 3 retries)
```

A builder can do what a struct literal cannot: a method can change several
fields together (`tls()` also switches to port 443), validate, or convert its
argument. The price is more code in the library. Many crates offer both, a
`Default` options struct for the simple cases and a builder on top.

Writing the builder is mechanical, and there are crates that do it. Chapter 19
uses one that also turns a missing argument into a compile error.

## Overloading on the number of arguments

Here is the last form of optional argument, and the one this book is really
interested in. Instead of several parameters, the function takes *one*, and the
caller may pass a plain value or a tuple of values. A trait accepts every shape
(`code/examples/ch03_tuple_arguments.rs`):

```rust
/// Everything `connect` accepts.
trait IntoEndpoint {
    fn into_endpoint(self) -> Endpoint;
}

/// `connect("example.org")`
impl IntoEndpoint for &str {
    fn into_endpoint(self) -> Endpoint {
        (self, 80).into_endpoint()
    }
}

/// `connect(("example.org", 8080))`
impl IntoEndpoint for (&str, u16) {
    fn into_endpoint(self) -> Endpoint {
        (self.0, self.1, Duration::from_secs(30)).into_endpoint()
    }
}

/// `connect(("example.org", 8080, Duration::from_secs(5)))`
impl IntoEndpoint for (&str, u16, Duration) {
    fn into_endpoint(self) -> Endpoint {
        let (host, port, timeout) = self;
        Endpoint {
            host: host.to_string(),
            port,
            timeout,
        }
    }
}

fn connect(target: impl IntoEndpoint) -> String {
    let Endpoint {
        host,
        port,
        timeout,
    } = target.into_endpoint();
    format!("{host}:{port} (timeout {timeout:?})")
}
```

```rust
println!("{}", connect("example.org"));
println!("{}", connect(("example.org", 8080)));
println!("{}", connect(("example.org", 8080, Duration::from_secs(5))));
```

```text
example.org:80 (timeout 30s)
example.org:8080 (timeout 30s)
example.org:8080 (timeout 5s)
```

From the caller's side, `connect` looks overloaded on its arity: one, two or
three things can be passed. From the compiler's side there is one function with
one parameter, and three impls of `IntoEndpoint`: for `&str`, for the pair
`(&str, u16)` and for the triple `(&str, u16, Duration)`. The impls even reuse
each other: the `&str` impl calls the pair impl with port 80, which calls the
triple impl with the default timeout. The double parentheses in
`connect(("example.org", 8080))` are the visible trace of the trick: the outer
pair belongs to the call, the inner pair builds the tuple.

Before you go on, think about what we did in terms of types. The argument's type
is a *tuple of the types of the values the caller wants to pass*. The trait is
implemented once per tuple type that makes sense. The function accepts any
tuple type with an impl. That is overloading on the number and the types of the
arguments, implemented as overloading on the type of one argument.

### Forgetting the parentheses

The double parentheses are easy to forget. Suppose a version of the library
that only has the `(&str, u16)` impl, and a caller who writes the call the way
they would in Java (`code/compile_fail/ch03_two_arguments.rs`):

```rust
pub fn caller() -> String {
    connect("example.org", 8080)
}
```

Before you read the diagnostics, guess what the compiler will suggest. Will it
notice that the two arguments, together, form a tuple that has an impl?

```text
error[E0277]: the trait bound `&str: IntoEndpoint` is not satisfied
  --> compile_fail/ch03_two_arguments.rs:29:13
   |
29 |     connect("example.org", 8080)
   |     ------- ^^^^^^^^^^^^^ the trait `IntoEndpoint` is not implemented for `&str`
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `IntoEndpoint` is implemented for `(&str, u16)`
  --> compile_fail/ch03_two_arguments.rs:13:1
   |
13 | impl IntoEndpoint for (&str, u16) {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `connect`
  --> compile_fail/ch03_two_arguments.rs:22:29
   |
22 | pub fn connect(target: impl IntoEndpoint) -> String {
   |                             ^^^^^^^^^^^^ required by this bound in `connect`

error[E0061]: this function takes 1 argument but 2 arguments were supplied
  --> compile_fail/ch03_two_arguments.rs:29:5
   |
29 |     connect("example.org", 8080)
   |     ^^^^^^^                ---- unexpected argument #2 of type `{integer}`
   |
note: function defined here
  --> compile_fail/ch03_two_arguments.rs:22:8
   |
22 | pub fn connect(target: impl IntoEndpoint) -> String {
   |        ^^^^^^^
help: remove the extra argument
   |
29 -     connect("example.org", 8080)
29 +     connect("example.org")
   |
```

It does not. There are two errors, and they are each correct about what they
see. The first, E0277, looks at the first argument alone: `connect` takes one
argument, so `"example.org"` must be the `target`, and `&str` does not implement
`IntoEndpoint` in this version of the library; the `help` points at the impl
that does exist, for `(&str, u16)`, which is the closest the compiler comes to
the real fix. The second error, E0061, says "this function takes 1 argument but 2
arguments were supplied", marks `8080` as "unexpected argument #2", and helps by
suggesting that you *remove* it.

Follow that suggestion and you are left with `connect("example.org")`, which in
this version of the library is still an E0277. The compiler's suggestions are
local repairs; they do not know that the two arguments belong together. The
lesson for library authors is that tuple arguments are a slightly unusual
interface, and worth a sentence in the documentation; the lesson for readers of
diagnostics is to read the `help` lines as hints, and the impls they point at as
the real information. Chapter 1 made the same point: the compiler talks about
trait bounds and impls, not about what you meant.

### The standard library does it: `ToSocketAddrs`

This design is in the standard library, in the signature of
`TcpStream::connect`, which in Rust 1.100 is
`pub fn connect<A: ToSocketAddrs>(addr: A) -> io::Result<TcpStream>`
(`library/std/src/net/tcp.rs`). `ToSocketAddrs` is implemented, in
`library/std/src/net/socket_addr.rs`, for `SocketAddr` and its V4 and V6
variants, for the pairs `(IpAddr, u16)`, `(Ipv4Addr, u16)`, `(Ipv6Addr, u16)`,
`(&str, u16)` and `(String, u16)`, for `str` and `String` (as `"host:port"`), for
a slice of `SocketAddr`s, and for any reference to a type that implements it. The
next program uses five of them (`code/examples/ch03_to_socket_addrs.rs`):

```rust
/// What `TcpStream::connect` does first with its argument.
fn first_address(target: impl ToSocketAddrs) -> SocketAddr {
    target.to_socket_addrs().unwrap().next().unwrap()
}
```

```rust
println!("{}", first_address("127.0.0.1:8080")); // &str
println!("{}", first_address(("127.0.0.1", 8080))); // (&str, u16)
println!("{}", first_address((Ipv4Addr::LOCALHOST, 8080))); // (Ipv4Addr, u16)
println!("{}", first_address(String::from("[::1]:9000"))); // String
let addr: SocketAddr = "10.0.0.1:443".parse().unwrap();
println!("{}", first_address(addr)); // SocketAddr
```

```text
127.0.0.1:8080
127.0.0.1:8080
127.0.0.1:8080
[::1]:9000
10.0.0.1:443
```

Each argument is an IP address, never a host name, so no impl needs to ask the
network. The impl for `(&str, u16)` first tries to parse the string as an IP
address and only falls back to a name lookup when that fails, which is why
`("127.0.0.1", 8080)` resolved without one. A different impl for each shape, each
with its own algorithm, behind one parameter: exactly our `IntoEndpoint`.

## From tuples of arguments to tuples of parameters

Here is the thought that leads from this chapter to the rest of the book.

In `connect(("example.org", 8080))`, the tuple type `(&str, u16)` describes the
values the *caller* passes. Now turn it around. Take a function, say an axum
handler:

```rust
async fn show(State(state): State<AppState>, Path(id): Path<usize>) -> String
```

Its parameter types also form a tuple type: `(State<AppState>, Path<usize>)`.
That tuple describes what the *function needs*. A framework that can build a
`State<AppState>` and a `Path<usize>` from a request can call `show`. A framework
that has a trait implemented for "functions whose parameter tuple consists of
things I can build" can accept `show`, and every other function of that kind, in
one generic method. The trait plays the role of `IntoEndpoint`; the tuple is no
longer written by the caller, it is read off the function's signature by the
compiler.

Three questions stand between us and that framework, and Part II answers them.
How can a generic bound talk about a function's parameter types? (Chapter 5:
`F: Fn(A, B) -> R` lets the compiler read `A`, `B` and `R` off any function.) How
can there be one impl per number of parameters without the impls conflicting?
(Chapter 6: a type parameter that keeps them apart.) And how do the pieces fit
into a library? (Chapter 7, step by step.)

## Common confusions

- **"Return-type overloading chooses the impl at run time, from the value."**
  The choice is made at compile time, from types. `"420".parse::<u8>()` fails at
  run time, but the decision to run the `u8` parser was made by the compiler.
- **"`let x: Vec<_>` means the compiler will pick any type."** `_` means "infer
  this part from the rest of the program". If the rest of the program does not
  determine it, you get one of the four errors above, not a guess.
- **"Adding `println!("{x}")` should tell the compiler the type."** It only adds
  the constraint "implements `Display`", which many types satisfy. The compiler
  never picks one of several candidates on your behalf.
- **"The compiler can always choose `Vec` when I write `collect()`."** It never
  chooses a default type for a trait bound. The only defaults in inference are
  for numeric literals (`i32` and `f64` when nothing else is known), which is why
  `let x = 3;` compiles and `let v = iter.collect();` does not.
- **"`impl Into<Option<T>>` makes the argument optional."** The caller must still
  pass something, at least `None`. What the trick removes is the `Some`. Rust has
  no parameters that can be omitted from a call.
- **"A tuple argument is the same as several arguments."** It is one value of a
  tuple type. That is precisely what makes it useful: one parameter, one type,
  one trait bound, and the tuple's type carries the information that would
  otherwise be spread over the parameter list.

## Summary

- A type parameter that appears only in a function's result is chosen by the
  caller's expectations: `parse` (`FromStr`), `collect` (`FromIterator`),
  `sum` (`Sum`), `Default::default`. The impls of the trait form the overload
  set; the expected type is the selector.
- The expected type can come from an annotation, a parameter, a return type, a
  field, a later use, a turbofish or a partial annotation with `_`. The compiler
  solves all the constraints of a body together.
- An impl for a tuple or an `Option` built from the impls for its parts
  (`impl<A: Zero, B: Zero> Zero for (A, B)`, `impl<T: FromConfig> FromConfig for
  Option<T>`) is a pattern you will see again.
- When nothing fixes the type, the compiler asks: E0282 (a type parameter),
  E0283 (the type in a trait bound), E0284 (an associated type), E0790 (the
  `Self` of a trait function). The fix is always more information, never a
  guess by the compiler.
- Optional arguments are `Option` parameters, `impl Into<Option<T>>` (which drops
  the `Some`), an options struct with `Default` and `..Default::default()`, or a
  builder.
- When exactly one impl can apply, the compiler uses it to infer unknown types:
  that is how a bare `None` becomes `Option<u16>`. This *inference by unique
  candidate* returns in Chapters 6 and 16.
- A trait implemented for a value and for tuples of values overloads a function
  on the number of its arguments; `TcpStream::connect` does this with
  `ToSocketAddrs`. Reading the tuple off a function's *parameters* instead of a
  caller's arguments is the idea behind axum and Bevy.

## Exercises

1. `let total = [1, 2, 3].iter().sum();` followed by `println!("{total}")` does
   not compile. Predict the error code before checking, then fix the line in
   three ways: with an annotation, with a turbofish, and by passing the sum
   directly to a function that takes an `f64`.
   *Hint:* `sum` has the signature `fn sum<S>(self) -> S where S: Sum<Self::Item>`.
   Watch out: once a line fixes the array's element type, other lines that use
   the same array must agree with it.

2. `total` from `code/examples/ch03_zero.rs` cannot sum a slice of `String`s, even
   if you implement `Zero for String`. Find out why, then write a function
   `concat_all(items: &[String]) -> String` that does work, using `+`.
   *Hint:* look at the impls of `Add` for `String` in the standard library. Why
   does `acc + s` compile where `s: &String`, when a generic bound would not
   accept it?

3. Extend `IntoEndpoint` from `code/examples/ch03_tuple_arguments.rs` so that
   `connect((String::from("example.org"), 8080))` and `connect(3000)` (meaning
   `localhost:3000`) both work. Does the literal `3000` need a type suffix?
   *Hint:* two more impls. Let them call the existing ones.

4. Explain, without running anything, why `connect2("example.org", 8080, None)`
   compiles although `None` alone does not say what kind of `Option` it is. Then
   explain why the same reasoning would fail if the standard library also had an
   impl `From<Option<Option<Duration>>> for Option<Duration>`.
   *Hint:* list the impls that could make `Option<?>: Into<Option<Duration>>`
   true.

5. Read the impl of `ToSocketAddrs for (&str, u16)` in the standard library's
   source (`library/std/src/net/socket_addr.rs` in your toolchain's `rust-src`).
   Would `TcpStream::connect(("localhost", 80))` ask the system's resolver for a
   name lookup? Would `TcpStream::connect(("127.0.0.1", 80))`?
   *Hint:* find `rustc --print sysroot`, then `lib/rustlib/src/rust/library`.
