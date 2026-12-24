# Chapter 1 · One Name, One Item

If you have written a web service with axum, you have written something like
this:

```rust
async fn health() -> &'static str { ... }
async fn show(State(state): State<AppState>, Path(id): Path<usize>) -> String { ... }

let app = Router::new()
    .route("/health", get(health))
    .route("/notes/{id}", get(show))
    .with_state(state);
```

and if you have written a game or a simulation with Bevy, something like this:

```rust
app.add_systems(Update, (tick, movement, report));
```

Look at the arguments. `get` receives `health`, a function with no parameters,
and then `show`, a function with two parameters of unrelated types. In Java or
C++ you would say that `get` is *overloaded*: there must be several functions
called `get`, one for each shape of handler. `add_systems` is stranger still: it
receives a *tuple* of functions, each with a different signature, and it would
accept a tuple of two, or five, or a tuple containing another tuple.

Rust has no function overloading. A name in a scope means exactly one thing.
And yet both calls compile, and both libraries let you write handlers and
systems of any shape you like, as long as the framework knows how to supply
their arguments. This book is about how that works, why it works, and how to
build the same machinery yourself.

This first chapter sets the stage. It shows what overloading is, what Rust
refuses to do and why, where the language lets one name mean several things
after all, and what Rust offers instead. It ends with two small programs, built
on the miniature axum and Bevy that come with this book, that you will be able
to explain line by line by the end of Part III.

**In this chapter you will learn:**
- what overloading is, and how it differs from generics and from dynamic
  dispatch
- which errors Rust reports when you try to overload a function or a method
  (E0428, E0592, E0201), and how to read them
- the one place where Rust lets two methods share a name, and how to call each
  of them (E0034 and fully qualified syntax)
- how to write the Rust equivalent of a pair of overloads: one generic function,
  one trait, one impl per kind of argument
- why a function in Rust is a value with a type of its own, and why that rules
  out overloaded names
- which kinds of overloading other languages offer, and which Rust tool covers
  each of them
- what the two programs that this book sets out to explain look like

## What overloading means

In languages with overloading, one name can be defined several times in the
same scope, as long as the definitions differ in their parameters. Here are two
Java methods called `area` (Java, not Rust; it is not compiled as part of this
book):

```text
int area(int side)               { return side * side; }
int area(int width, int height)  { return width * height; }
```

At a call such as `area(3)` or `area(3, 4)`, the compiler looks at the number
and the static types of the arguments and picks the definition that fits best.
The choice is made at compile time, from types the compiler can see at the call
site. Each definition has its own body; the two bodies need not have anything in
common.

That last point is what separates overloading from the other kinds of
polymorphism you know. In 1967, Christopher Strachey distinguished two of them
in lecture notes that are still the standard reference, *Fundamental Concepts in
Programming Languages*:

- **Parametric polymorphism**: one piece of code works uniformly for all types.
  `Vec<T>::len` is the same code whatever `T` is; it never looks at `T`. Rust's
  generics are parametric in this sense.
- **Ad hoc polymorphism**: one name stands for different code at different
  types. `area(int)` and `area(int, int)` are two unrelated functions that
  happen to share a name. Overloading is the classic example.

There is a third axis: *when* the choice is made. Overloading is resolved
statically, from the types at the call site. A virtual method call in Java, or
a call through `dyn Trait` in Rust, is resolved dynamically, from the type of
the value at run time. This book is about static resolution: every technique in
it lets the compiler pick the code, and nothing is left for run time except, in
a few places that we will point out, a single pointer to a function that has
already been chosen.

## Rust says no

Let us try. Here is the Java pair, translated to Rust
(`code/compile_fail/ch01_duplicate_fn.rs`):

```rust
pub fn area(side: f64) -> f64 {
    side * side
}

pub fn area(width: f64, height: f64) -> f64 {
    width * height
}
```

Before you read on: what do you expect the compiler to say? That the second
`area` has the wrong number of parameters? That a call is ambiguous? The
compiler rejects the program before it looks at any call:

```text
error[E0428]: the name `area` is defined multiple times
  --> compile_fail/ch01_duplicate_fn.rs:10:1
   |
 6 | pub fn area(side: f64) -> f64 {
   | ----------------------------- previous definition of the value `area` here
...
10 | pub fn area(width: f64, height: f64) -> f64 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `area` redefined here
   |
   = note: `area` must be defined only once in the value namespace of this module
```

Read the diagnostic from the top. The error code is E0428, and the message is
about a *name*, not about a function: "the name `area` is defined multiple
times". The first label, under the first definition, says "previous definition
of the *value* `area` here". The caret label, under the second definition, says
"`area` redefined here". The note says where the name lives: "the value
namespace of this module".

That word, *value*, is the first clue to Rust's design. A function's name does
not name a group of definitions that a call will choose from. It names one item,
which is a value, in the same namespace as constants and statics. A module has
one value namespace (and one type namespace, and one macro namespace), and a
namespace maps each name to one thing. The parameters never enter the picture:
the compiler does not compare the two signatures, because by the time it would,
the name is already taken.

### Methods

Methods do not fare better. Here are two `scale` methods on one type, in one
`impl` block (`code/compile_fail/ch01_duplicate_in_one_block.rs`):

```rust
impl Rect {
    pub fn scale(&mut self, k: f64) {
        self.w *= k;
        self.h *= k;
    }

    pub fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }
}
```

```text
error[E0592]: duplicate definitions with name `scale`
  --> compile_fail/ch01_duplicate_in_one_block.rs:16:5
   |
11 |     pub fn scale(&mut self, k: f64) {
   |     ------------------------------- other definition for `scale`
...
16 |     pub fn scale(&mut self, kw: f64, kh: f64) {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ duplicate definitions for `scale`
```

The code is different, E0592, and so is the wording: "duplicate definitions with
name `scale`". The caret points at the second definition ("duplicate definitions
for `scale`") and the dashes at the first ("other definition for `scale`"). The
methods of a type live in a namespace that belongs to the type, and it maps each
name to one item, just like a module's.

Splitting the methods over two `impl` blocks does not help, because all the
inherent `impl` blocks of a type contribute to that same namespace
(`code/compile_fail/ch01_duplicate_methods.rs`):

```rust
impl Rect {
    pub fn scale(&mut self, k: f64) {
        self.w *= k;
        self.h *= k;
    }
}

impl Rect {
    pub fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }
}
```

```text
error[E0592]: duplicate definitions with name `scale`
  --> compile_fail/ch01_duplicate_methods.rs:12:5
   |
12 |     pub fn scale(&mut self, k: f64) {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ duplicate definitions for `scale`
...
19 |     pub fn scale(&mut self, kw: f64, kh: f64) {
   |     ----------------------------------------- other definition for `scale`
```

Same code, same message. Only the labels moved: this time the caret marks the
first definition and the dashes the second. Which of the two gets the caret
does not matter; the point is that there are two.

There is a third variant, inside an implementation of a *trait*. A trait
declares each method once, so an `impl` of that trait must define each method
once (`code/compile_fail/ch01_duplicate_in_impl.rs`):

```rust
impl Scale for Rect {
    fn scale(&mut self, k: f64) {
        self.w *= k;
        self.h *= k;
    }

    fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }
}
```

```text
error[E0201]: duplicate definitions with name `scale`:
  --> compile_fail/ch01_duplicate_in_impl.rs:21:5
   |
10 |   pub trait Scale {
11 |       fn scale(&mut self, k: f64);
   |       ---------------------------- item in trait
...
15 |   impl Scale for Rect {
16 | /     fn scale(&mut self, k: f64) {
17 | |         self.w *= k;
18 | |         self.h *= k;
19 | |     }
   | |_____- previous definition here
20 |
21 | /     fn scale(&mut self, kw: f64, kh: f64) {
22 | |         self.w *= kw;
23 | |         self.h *= kh;
24 | |     }
   | |_____^ duplicate definition
```

This time the code is E0201, and the diagnostic has three labels: "item in
trait" points at the declaration in `trait Scale`, "previous definition here"
at the first `scale` of the impl, and "duplicate definition" at the second. The
compiler does not even complain that the second `scale` takes an extra
parameter, which would not match the trait: it stops at the duplicated name.

> [!NOTE]
> `rustc --explain E0201` still shows an inherent `impl` block as its first
> example, but Rust 1.101 reports duplicates in inherent impls as E0592, as the
> two programs above show. E0201 is what you get inside a trait impl.

So the compiler has three errors for the same idea, and none of them mentions
the parameters. In Rust, overloading is not a feature with restrictions; there
is simply no place in the language where a second definition of a name could
go.

## The one exception: the same name in two traits

There is one way to give a type two methods with the same name: put them in two
different traits. A report can be rendered as a one-line summary and as HTML,
and both traits may well call their method `render`
(`code/compile_fail/ch01_ambiguous_method.rs`):

```rust
pub trait Summary {
    fn render(&self) -> String;
}

pub trait Html {
    fn render(&self) -> String;
}

impl Summary for Report {
    fn render(&self) -> String {
        format!("Report: {}", self.title)
    }
}

impl Html for Report {
    fn render(&self) -> String {
        format!("<h1>{}</h1>", self.title)
    }
}
```

All of this compiles. The two methods are not in the type's namespace; each is
in its trait's. The trouble starts at a call that does not say which trait it
means:

```rust
pub fn caller(report: &Report) -> String {
    report.render()
}
```

Predict the outcome. Will the compiler pick one, by the order of the impls,
perhaps? It will not:

```text
error[E0034]: multiple applicable items in scope
  --> compile_fail/ch01_ambiguous_method.rs:33:12
   |
33 |     report.render()
   |            ^^^^^^ multiple `render` found
   |
note: candidate #1 is defined in an impl of the trait `Html` for the type `Report`
  --> compile_fail/ch01_ambiguous_method.rs:25:5
   |
25 |     fn render(&self) -> String {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
note: candidate #2 is defined in an impl of the trait `Summary` for the type `Report`
  --> compile_fail/ch01_ambiguous_method.rs:19:5
   |
19 |     fn render(&self) -> String {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: disambiguate the method for candidate #1
   |
33 -     report.render()
33 +     Html::render(&report)
   |
help: disambiguate the method for candidate #2
   |
33 -     report.render()
33 +     Summary::render(&report)
   |
```

The error is E0034, "multiple applicable items in scope", and the caret under
`render` says "multiple `render` found". The two notes list the candidates and
where each is defined, in an impl of `Html` and in an impl of `Summary`. The two
`help` sections then do something useful: they rewrite the call for each
candidate, as `Html::render(&report)` and `Summary::render(&report)`.

That rewritten form is the key. A trait method is a function that lives in the
trait's namespace, so you can name it through the trait, and pass the receiver
as an ordinary argument. When you also want to name the type, there is *fully
qualified syntax*, `<Type as Trait>::method`. The working version of the program
uses both (`code/examples/ch01_two_traits_same_name.rs`):

```rust
// Name the trait: the method is a function in the trait's namespace.
println!("{}", Summary::render(&report));
// Name the trait and the type: fully qualified syntax.
println!("{}", <Report as Html>::render(&report));
```

There is a third way, and it is the one that matters most for this book. Inside
a generic function, the bound says which trait a method call means:

```rust
// In generic code, the bound decides which `render` the call means.
fn as_summary<T: Summary>(x: &T) -> String {
    x.render()
}
println!("{}", as_summary(&report));
```

`x.render()` in `as_summary` is not ambiguous, because the only thing the
function knows about `T` is that it implements `Summary`. The output shows the
three calls:

```text
Report: Q3
<h1>Q3</h1>
Report: Q3
```

Notice what happened. We wanted one name, `render`, to mean two things, and Rust
let us, but only by putting each meaning in a different trait and making every
call say, directly or through a bound, which trait it means. This is the general
shape of everything that follows: **Rust does not overload names; it lets a
trait have many implementations, and lets the types decide which one runs.**

## The Rust way: one function, one trait, many impls

Let us go back to the two `area` functions and write them the Rust way. There
will be one function called `area`. What varies between the calls, a side or a
width and a height, becomes the *type* of its argument, and a trait says which
types are allowed (`code/examples/ch01_area_the_rust_way.rs`):

```rust
/// Everything `area` accepts.
trait Shape {
    fn area(self) -> f64;
}

/// A square, given by its side.
impl Shape for f64 {
    fn area(self) -> f64 {
        self * self
    }
}

/// A rectangle, given by its width and height.
impl Shape for (f64, f64) {
    fn area(self) -> f64 {
        self.0 * self.1
    }
}
```

`Shape` has two implementations: one for `f64`, read as the side of a square,
and one for the tuple `(f64, f64)`, read as the width and height of a
rectangle. Each implementation has its own body, exactly like the two Java
methods. The function itself is generic, and its body does nothing but call the
trait:

```rust
fn area(shape: impl Shape) -> f64 {
    shape.area()
}
```

`impl Shape` in argument position means "some type that implements `Shape`",
chosen by the caller; it is a shorter way of writing
`fn area<S: Shape>(shape: S) -> f64`. Now the calls:

```rust
println!("{}", area(3.0));
println!("{}", area((3.0, 4.0)));
println!("{:.4}", area(Circle { radius: 1.0 }));
```

```text
9
12
3.1416
```

Compare the second call with Java's `area(3, 4)`. Rust's version has two pairs
of parentheses, `area((3.0, 4.0))`: it calls `area` with *one* argument, a
tuple. That is the price of having one function: a function has one parameter
list, so the variation has to be packed into the type of an argument. Chapter 3
uses the same trick for optional arguments, and the standard library uses it in
`TcpStream::connect`.

What does the compiler do with these calls? For `area(3.0)` it instantiates the
generic function with `S = f64`, and inside that copy, `shape.area()` is a call
to the `f64` impl. For `area((3.0, 4.0))` it makes a second copy with
`S = (f64, f64)`, which calls the other impl. This is called
*monomorphization*: every generic function is compiled once per combination of
type arguments it is used with, and each copy calls the right implementation
directly. Nothing is decided at run time. The result is the same machine code you
would get from two separately named functions, which is what Java's overloads
are too.

The third call shows the difference that matters. `Circle` is a new type with a
third implementation of `Shape`:

```rust
/// A type from "another crate": it joins the set with one more impl.
struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn area(self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}
```

That impl could live in another module, or in another crate that depends on
yours: the set of things `area` accepts is *open*. A Java class that wants to add
an overload of `area` has to edit the class that declares the others.

### No conversions behind your back

Here is a call that Java accepts. Before you read on, decide whether Rust does
(`code/compile_fail/ch01_integer_area.rs`):

```rust
pub fn caller() -> f64 {
    area(3)
}
```

In Java, `area(3)` would pick `area(int)` directly, and if there were only
`area(double)`, it would convert the `int` to a `double` and call that. Overload
resolution in Java and C++ is a search through definitions *and conversions*,
with ranking rules for when several fit. Rust has neither:

```text
error[E0277]: the trait bound `{integer}: Shape` is not satisfied
  --> compile_fail/ch01_integer_area.rs:26:10
   |
26 |     area(3)
   |     ---- ^ the trait `Shape` is not implemented for `{integer}`
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `Shape` is implemented for `f64`
  --> compile_fail/ch01_integer_area.rs:8:1
   |
 8 | impl Shape for f64 {
   | ^^^^^^^^^^^^^^^^^^
note: required by a bound in `area`
  --> compile_fail/ch01_integer_area.rs:20:25
   |
20 | pub fn area(shape: impl Shape) -> f64 {
   |                         ^^^^^ required by this bound in `area`
```

The message is E0277, the error you will meet most often in this book: "the
trait bound `{integer}: Shape` is not satisfied". `{integer}` is how the compiler
writes the type of an integer literal whose exact type it has not decided yet; it
could still become `i32` or `u8` or any other integer type, but not `f64`. The
caret under `3` says "the trait `Shape` is not implemented for `{integer}`". The
dashes under `area` say that the requirement comes from this call: "required by a
bound introduced by this call". The `help` points at the impl the compiler
considered closest, `impl Shape for f64`, and the final `note` shows the bound
itself, in the signature of `area`.

That last note is worth noticing, because it is the shape of every error in this
book. The compiler never says "no overload of `area` matches". It says which
*trait bound* failed, for which *type*, and where the bound was written. The fix
here is to write `3.0`. Nothing converts an integer to a float implicitly in
Rust, not even to make a call work.

## Why Rust has no overloaded names

The Rust project has never added overloading, and the reasons usually given are
worth knowing, because each of them explains something about the techniques in
this book. What follows is a summary of the arguments you will find in
discussions of the language, not a quotation from a design document.

### A function is a value, and its type is its own

In Rust, a function name used without a call is a value. You can put it in a
variable, pass it to a function, store it in a struct. And the type of that
value is not "a function from `i32` to `i32`": every function has a type of its
own, a *function item type*, which no other function shares. The next program
makes this visible (`code/examples/ch01_fn_items_are_values.rs`). The helper
`type_of` prints the name of a value's type with `std::any::type_name`, whose
exact output is meant for humans and not guaranteed to stay the same between
compiler versions:

```rust
let f = double;
let g = square;
println!("f has type {} ({} bytes)", type_of(&f), size_of_val(&f));
println!("g has type {} ({} bytes)", type_of(&g), size_of_val(&g));
```

Before you run it: `double` and `square` have the same signature,
`fn(i32) -> i32`. Do `f` and `g` have the same type? How large is a value that
holds a function?

```text
f has type ch01_fn_items_are_values::double (0 bytes)
g has type ch01_fn_items_are_values::square (0 bytes)
p has type fn(i32) -> i32 (8 bytes)
double(7), square(7) = [14, 49]
add_one has type ch01_fn_items_are_values::main::{{closure}} (0 bytes)
```

Look at the first two lines. The type of `f` is named after the function,
`ch01_fn_items_are_values::double`, and it is different from the type of `g`.
And both are zero bytes: a value of type "the function `double`" carries no
data, because the type alone says which code to run. The compiler error messages
write these types as `fn(i32) -> i32 {double}`: a signature, plus the name of the
one function that has the type.

A value that can hold *either* function needs a different type, a *function
pointer*, written `fn(i32) -> i32`. Function items convert to it, and the
conversion turns a zero-sized value into a real pointer:

```rust
let p: fn(i32) -> i32 = double;
println!("p has type {} ({} bytes)", type_of(&p), size_of_val(&p));

let table: [fn(i32) -> i32; 2] = [double, square];
let results: Vec<i32> = table.iter().map(|h| h(7)).collect();
println!("double(7), square(7) = {results:?}");
```

The third line of the output shows the pointer: type `fn(i32) -> i32`, eight
bytes on this machine. The array `table` can hold both functions only because
both were converted to the pointer type. Closures follow the same rule as
function items: each closure has its own anonymous type, zero bytes if it
captures nothing, as the last line shows:

```rust
let add_one = |x: i32| x + 1;
println!(
    "add_one has type {} ({} bytes)",
    type_of(&add_one),
    size_of_val(&add_one)
);
```

Now imagine that `area` could be overloaded. What would `let f = area;` mean?
`f` would have to hold both definitions at once, with a type that says "a
function from `f64`, and also a function from `(f64, f64)`". Rust's type system
has no such type. Every item has exactly one type, and a name is a path to an
item. Chapter 5 returns to function types in detail, because they are what the
whole pattern of this book is built on: a framework can find out a function's
parameter types *because* each function has a precise type of its own.

### Inference works in both directions

Rust infers types from the arguments of a call, but also from what is expected
of the result, and from how a value is used later. Consider one ordinary line:

```rust
let doubled: Vec<i32> = numbers.iter().map(|n| n * 2).collect();
```

The type of `n` is written nowhere: the compiler takes it from the signature of
`map`, which says that the closure receives the iterator's items. The type of the
collection is written only on the left: `collect` can build many kinds of
collections, and the annotation, flowing *backwards* into the call, picks one
(Chapter 3 is about exactly this). Information travels from the arguments to the
result and from the result to the arguments.

Now suppose `map` were overloaded, say once for closures of one argument and once
for closures of two. To pick a definition, the compiler would need to know the
closure's type; to know the closure's type, it would need the signature of the
definition it has not picked yet. Overload resolution and bidirectional inference
pull against each other, and languages that have both need careful rules (and
sometimes give up on large expressions). Rust chose inference, and put the
variation in traits, where it can be resolved one bound at a time.

### Errors that point at one place

When a call to an overloaded function fails, the compiler can only say that "no
candidate matches" and list the candidates. When a call to a generic function
fails, the compiler can say which bound on which parameter is not satisfied, and
where that bound was written. You will read many such diagnostics in this book,
and you will see that the libraries we study work hard to make them precise.

### Open instead of closed

A set of overloads is closed: the definitions are written in one place, and no
one else can add to them. A trait is open: anyone can implement your trait for
their own type, in their own crate, without touching yours. This is not a
detail. axum lets you write your own extractors, and Bevy your own system
parameters, precisely because they are traits that your code can implement.
Chapter 6 explains the rules that keep this openness safe.

## What can be overloaded, and what Rust offers instead

"Overloading" bundles several different wishes. It helps to separate them,
because Rust answers each with a different tool:

| What varies | Example elsewhere | Rust's tool | Chapter |
|---|---|---|---|
| the type of an argument | Java, C++ overloads | a trait with one impl per type | 2 |
| the operands of an operator | C++ `operator*` | `std::ops` traits with an `Rhs` parameter | 2 |
| the type of the result | Haskell type classes | a trait chosen by the expected type | 3 |
| optional arguments | Python, C#, Swift | `Option`, `Default`, builders | 3 |
| the number of arguments | Java, C++ overloads | a trait over a tuple of types | 3, 7 |
| which traits a type has | C++ templates | autoref specialization | 4 |
| the shape of a function | (no common name) | a trait over a function's parameter types | 5–15 |
| the syntax of a call | Lisp macros | `macro_rules!`, procedural macros | 12, 13 |

The first rows are everyday Rust; you have used most of them without calling
them overloading, and Chapters 2 to 4 make them explicit. The row this book is
really about is the one with no common name: overloading on the *shape of a
function*, on the number and types of its parameters. That is what `get` and
`add_systems` do. They accept a function as an argument, and they behave
differently depending on what that function needs. The function itself is the
argument being overloaded on.

## A preview: two programs this book explains

The code that comes with this book includes two libraries that are miniature
versions of axum and Bevy: `code/crates/mini-axum` and `code/crates/mini-bevy`.
They keep the traits, the type parameters and the trait implementations of the
real libraries, and leave out everything that has nothing to do with types: there
is no network, no HTTP parser, no thread pool and no renderer. Here is what they
can do.

### A web service

The first program is a tiny note-taking service
(`code/examples/ch01_teaser_axum.rs`). It has four handlers:

```rust
// No arguments.
async fn health() -> &'static str {
    "ok"
}

// One argument: the shared state.
async fn list(State(state): State<AppState>) -> String {
    state.notes.lock().unwrap().join(", ")
}

// Two arguments: the state and a parameter taken from the path.
async fn show(
    State(state): State<AppState>,
    Path(id): Path<usize>,
) -> Result<String, (StatusCode, &'static str)> {
    let notes = state.notes.lock().unwrap();
    notes
        .get(id)
        .cloned()
        .ok_or((StatusCode::NOT_FOUND, "no such note"))
}

// Two arguments again, but the second one consumes the request's body.
async fn create(State(state): State<AppState>, body: String) -> (StatusCode, String) {
    let mut notes = state.notes.lock().unwrap();
    notes.push(body);
    (StatusCode::CREATED, format!("note {}", notes.len() - 1))
}
```

Look at the signatures. `health` takes nothing. `list` takes the shared state,
wrapped in `State`. `show` takes the state and a number parsed from the path,
wrapped in `Path`. `create` takes the state and the request's body, as a
`String`. They return four different types, too. The router registers them all:

```rust
let app = Router::new()
    .route("/health", get(health))
    .route("/notes", get(list).post(create))
    .route("/notes/{id}", get(show))
    .route("/version", get("0.1.0")) // not even a function: a value
    .with_state(AppState::default());
```

Every handler goes through the same function, `get` or `post`, and the last
route does not even pass a function: it passes the string `"0.1.0"`. The program
sends a few requests to the router and prints the responses:

```text
GET /health      -> 200 ok
POST /notes      -> 201 note 0
POST /notes      -> 201 note 1
GET /notes       -> 200 buy milk, call Ada
GET /notes/1     -> 200 call Ada
GET /notes/7     -> 404 no such note
GET /version     -> 200 0.1.0
```

Here is the signature of `get` in `code/crates/mini-axum/src/routing.rs`, which
has the same shape as in axum 0.8.9 (shown without its body):

```rust
pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
```

One function, generic over the handler `H`. The bound `H: Handler<T, S>` says
that `H` must implement a trait called `Handler`, which has two type parameters.
`S` is the type of the state. But what is `T`? No caller ever writes it, no
argument has that type, and nothing is returned that mentions it. It is the most
important type parameter in this book, and Chapters 6 and 7 are about where it
comes from.

### A simulation

The second program moves a few entities around
(`code/examples/ch01_teaser_bevy.rs`). Its *systems* are plain functions:

```rust
fn tick(mut time: ResMut<Time>) {
    time.frame += 1;
}

fn movement(mut moving: Query<(&mut Position, &Velocity)>, time: Res<Time>) {
    for (position, velocity) in &mut moving {
        position.0 += velocity.0 * time.step;
    }
}

fn report(mut all: Query<(Entity, &Position)>, time: Res<Time>) {
    for (entity, position) in &mut all {
        println!(
            "frame {}: entity {} at {:.1}",
            time.frame, entity.0, position.0
        );
    }
}

fn count_runs(mut runs: Local<u32>) {
    *runs += 1;
    println!("count_runs has run {} time(s)", *runs);
}
```

Again, four signatures with nothing in common. `tick` asks for mutable access to
a resource, `ResMut<Time>`. `movement` asks for every entity that has both a
position and a velocity, and for read access to the time. `report` asks for
every entity with a position. `count_runs` asks for a counter that belongs to it
alone and survives from one run to the next. The application adds all four in
one call:

```rust
let mut app = App::new();
app.insert_resource(Time {
    step: 0.5,
    frame: 0,
});
app.world.spawn((Position(0.0), Velocity(2.0)));
app.world.spawn(Position(10.0));
app.add_systems((tick, movement, report, count_runs));
app.update().update();
```

The argument of `add_systems` is a tuple of four values of four different
function item types. Two updates produce this output:

```text
frame 1: entity 0 at 1.0
frame 1: entity 1 at 10.0
count_runs has run 1 time(s)
frame 2: entity 0 at 2.0
frame 2: entity 1 at 10.0
count_runs has run 2 time(s)
```

Nothing in either program is magic. There is no reflection, no code generation
at run time, no macro at the call site. Every call is checked by the compiler
against ordinary trait bounds, and every handler and system is called directly,
with arguments the library builds from its context. What makes it possible is a
small number of ordinary features used together:

- traits with several implementations (Chapters 2 to 4);
- the fact that a generic bound can name a function's parameter types
  (Chapter 5);
- a type parameter whose only job is to keep implementations apart, inferred by
  the compiler and never written by the user (Chapter 6);
- one implementation per number of arguments, generated by a macro, and a way of
  storing the result without its type (Chapter 7).

Chapter 7 builds the mechanism from scratch, one verified step at a time.
Chapters 8 to 11 then open mini-axum and mini-bevy and compare them with the
real libraries. By the end of Chapter 11 you will be able to read every line of
the two programs above, and every error message they can produce.

## Common confusions

- **"Rust has overloading: `+` works on integers, floats and strings."** It
  works through a trait, `Add`, with one implementation per type. The name `+`
  means one thing, "call `Add::add`", and the types choose the implementation.
  Chapter 2 builds operators with several right-hand sides.
- **"Generics are overloading."** A generic function has one body that works for
  all types (parametric polymorphism). Overloading means different bodies for
  different types (ad hoc polymorphism). In Rust, the different bodies live in
  trait impls, and a generic function reaches them through its bounds.
- **"Two modules can each have an `area`, so Rust has overloading after all."**
  They are two items with two paths, `geometry::area` and `land::area`. Importing
  both under the same name into one module is rejected, as Exercise 1 shows.
- **"Shadowing is overloading."** `let x = 5; let x = "five";` declares a second
  variable that hides the first. At any point, `x` means one thing.
- **"`dyn Trait` is how Rust does overloading."** A call through `dyn Trait` is
  dynamic dispatch: the code is chosen at run time from the value. Overloading is
  resolved at compile time. Both have their place; this book is about the
  static kind.

## Summary

- Overloading is ad hoc polymorphism resolved statically: one name, several
  definitions, the compiler picks one from the types at the call site.
- Rust rejects a second definition of a name before it looks at parameters:
  E0428 for functions in a module, E0592 for inherent methods (in one impl block
  or several), E0201 inside a trait impl.
- Two traits may each give a type a method with the same name. A call that does
  not say which one is ambiguous (E0034); name the trait (`Html::render(&r)`),
  use fully qualified syntax (`<Report as Html>::render(&r)`), or call through a
  bound.
- A function item is a value with a zero-sized type of its own; it converts to a
  function pointer type such as `fn(i32) -> i32`. An overloaded name would need
  one value with several types, which Rust's type system does not have.
- The Rust equivalent of a pair of overloads is one generic function and one
  trait with an impl per kind of argument. The set is open (other code can add
  impls), it is resolved at compile time by monomorphization, and nothing is
  converted implicitly: a missing impl is an E0277 that names the failed bound.
- Rust offers a different tool for each kind of overloading: traits for argument
  and result types, operator traits, `Option` and builders for optional
  arguments, tuples for arity, autoref specialization for bounds, and macros for
  syntax.
- The subject of this book is overloading on the shape of a function, which axum
  and Bevy use to accept handlers and systems of any signature. It rests on
  ordinary traits and on a type parameter that the compiler infers.

## Exercises

1. Put two functions called `parse`, with the same signature, in two modules
   `json` and `toml`. Does that compile? Now import both into the parent module
   with `use json::parse;` and `use toml::parse;`. Predict the error code and the
   help the compiler offers, then check, and fix the program in two different
   ways.
   *Hint:* imports put names into the importing module's namespace; compare the
   note with the one of E0428.

2. Without running it, predict how many bytes `size_of_val(&[double, double])`
   and `size_of_val(&[double, square])` print, with `double` and `square` from
   `code/examples/ch01_fn_items_are_values.rs`. Then run it.
   *Hint:* an array has one element type. What type can hold two different
   function items?

3. Give `Report` from `code/examples/ch01_two_traits_same_name.rs` an inherent
   method also called `render`. Does `report.render()` become ambiguous? Can you
   still call the two trait methods?
   *Hint:* method lookup looks at inherent methods before trait methods.

4. Add a route `DELETE /notes/{id}` to the notes service of
   `code/examples/ch01_teaser_axum.rs`, with a handler that removes the note and
   answers 404 if there is no such note. mini-axum has a `delete` function next
   to `get` and `post`.
   *Hint:* the handler needs both the state and the path parameter; return a
   `Result` whose error type is `StatusCode`.

5. Add a system `speed_up` to `code/examples/ch01_teaser_bevy.rs` that doubles
   every velocity, and add it to the tuple between `tick` and `movement`. Predict
   the positions printed after two updates.
   *Hint:* a query for `&mut Velocity` alone matches the entities that have a
   velocity, whether or not they have a position.
