# Chapter 16 · Why It Works: Traits as a Logic Program

By now you have watched the compiler find a type that nobody wrote many times.
You call `get(echo)`, and somewhere between your code and the router a tag
`T` appears in `Handler<T, S>`, with exactly the right value. You add a tuple of
systems to a schedule, and every element gets a marker. This chapter asks where
those types come from, and answers with one picture: **impls are rules, the
compiler searches for a proof, and the tags are the proofs it finds.**

Let us start by looking at some of them. The program
`code/examples/ch16_proof_tags.rs` asks the compiler for the tag of a few
mini-axum handlers and the marker of a few mini-bevy systems. The helpers have
the same bounds as `get` and `add_systems`, so the compiler infers the same
types, and they return their names (with module paths removed by
`mini_bevy::short_type_name`; like the `std::any::type_name` it is built on, its
exact output is not guaranteed by Rust, but it is stable for a pinned compiler):

```rust
/// The tag `T` of `H: Handler<T, S>`, for a router whose state is `S`.
fn tag_of<T, S, H: Handler<T, S>>(_: &H) -> String {
    short_type_name::<T>()
}

/// The marker `M` of `Sys: IntoSystem<(), (), M>`.
fn marker_of<M, Sys: IntoSystem<(), (), M>>(_: &Sys) -> String {
    short_type_name::<M>()
}
```

Before you run it, try to predict the five tags for these handlers, from what
you know of Chapter 8: `hello()` takes nothing, `note` takes a `Path<u32>`,
`echo` takes a `Method` and a `String` body, `admin` takes a `State<AppState>`
and an `ApiKey` (a custom parts extractor), and the last one is the plain value
`"pong"`.

```rust
println!("hello -> {}", tag_of::<_, (), _>(&hello));
println!("note  -> {}", tag_of::<_, (), _>(&note));
println!("echo  -> {}", tag_of::<_, (), _>(&echo));
println!("admin -> {}", tag_of::<_, AppState, _>(&admin));
println!("value -> {}", tag_of::<_, (), _>(&"pong"));
```

```text
hello -> ((),)
note  -> (ViaParts, Path<u32>)
echo  -> (ViaRequest, Method, String)
admin -> (ViaParts, State<AppState>, ApiKey)
value -> IntoResponseHandler
```

and three systems: `tick` takes a `ResMut<Time>`, `award` a `ResMut<Score>` and
a `Res<Time>`, and `setup` the whole `&mut World`:

```rust
println!("tick  -> {}", marker_of(&tick));
println!("award -> {}", marker_of(&award));
println!("setup -> {}", marker_of(&setup));
```

```text
tick  -> (IsFunctionSystem, fn(ResMut<'_, Time>))
award -> (IsFunctionSystem, fn(ResMut<'_, Score>, Res<'_, Time>))
setup -> (IsExclusiveFunctionSystem, fn(&'_ mut World))
```

Each of these types encodes *how* the compiler convinced itself that the
function is a handler or a system: which impl it used, and which impls it used
for the pieces. By the end of the chapter you will read them as fluently as a
signature. Along the way, several rules that may have looked arbitrary (no
overlapping impls, "type annotations needed" in calls where you wrote nothing
ambiguous, impls you are not allowed to write) will turn out to be consequences
of the same picture.

**In this chapter you will learn:**
- what a trait bound is at run time: a dictionary of functions, which
  monomorphization removes and `dyn` keeps
- how to read every impl as a rule with premises and a conclusion
- how the compiler combines rules into a proof, how to make a proof print
  itself, and how to read a trait error as a failed proof
- why coherence makes proofs unique, and why that matters
- how to read the tags of axum, Bevy and curried handlers as proofs
- how inference by unique candidate works, and how a new impl elsewhere can
  break a call that did not change
- which rules other crates may add, and which they may not

## What a bound is: a dictionary

Begin with a question that seems unrelated: what *is* a trait bound, when the
program runs? Take a small trait and a generic function
(`code/examples/ch16_dictionary_passing.rs`):

```rust
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

pub struct Circle(pub f64);
pub struct Square(pub f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0 // a rough pi keeps the output short
    }
    fn name(&self) -> String {
        "circle".to_string()
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> String {
        "square".to_string()
    }
}

/// Generic code: works for every `T` that has a `Shape` impl.
fn describe<T: Shape>(shape: &T) -> String {
    format!("{} of area {}", shape.name(), shape.area())
}
```

`describe` works for every `T` with a `Shape` impl. One way to implement such a
function, the way it is often explained for Haskell's type classes, is to pass
the impl as an extra, hidden argument: a record with one function per method of
the trait. That record is called a *dictionary*. We can write it out by hand:

```rust
/// The impl, written out as a value: one function pointer per method.
pub struct ShapeDict<T> {
    area: fn(&T) -> f64,
    name: fn(&T) -> String,
}

/// The dictionaries of the two impls above.
fn circle_dict() -> ShapeDict<Circle> {
    ShapeDict {
        area: |c| 3.0 * c.0 * c.0,
        name: |_| "circle".to_string(),
    }
}

fn square_dict() -> ShapeDict<Square> {
    ShapeDict {
        area: |s| s.0 * s.0,
        name: |_| "square".to_string(),
    }
}

/// `describe`, with the bound replaced by an explicit argument.
fn describe_explicit<T>(dict: &ShapeDict<T>, shape: &T) -> String {
    format!("{} of area {}", (dict.name)(shape), (dict.area)(shape))
}
```

`ShapeDict<Circle>` *is* the impl `Shape for Circle`, turned into a value, and
`describe_explicit` is `describe` with its bound replaced by a parameter. The
first lines of the output show that the two agree:

```rust
// 1. A bound, and the same thing with the dictionary passed by hand.
println!("{}", describe(&Circle(1.0)));
println!("{}", describe_explicit(&circle_dict(), &Circle(1.0)));
println!("{}", describe_explicit(&square_dict(), &Square(2.0)));

// 2. A dictionary built from another one.
let squares = vec![Square(1.0), Square(2.0), Square(3.0)];
println!("total area {}", vec_dict(&square_dict()).area(&squares));

// 3. Static dispatch needs no dictionary at run time; `dyn` carries one.
println!("size of &Circle:    {} bytes", size_of::<&Circle>());
println!("size of &dyn Shape: {} bytes", size_of::<&dyn Shape>());

// 4. Erasure: values of different types, each with its own function pointer.
let erased: Vec<Erased> = vec![erase(Circle(2.0)), erase(Square(5.0))];
for (value, show) in &erased {
    println!("{}", show(value.as_ref()));
}
```

```text
circle of area 3
circle of area 3
square of area 4
total area 14
size of &Circle:    8 bytes
size of &dyn Shape: 16 bytes
circle of area 12
square of area 25
```

This view of traits goes back to the paper that introduced type classes, "How
to make ad-hoc polymorphism less ad hoc" by Philip Wadler and Stephen Blott
(POPL 1989). Its title is the topic of this book: a principled way to give one
name several meanings.

What about an impl with a `where` clause, such as
`impl<T: Shape> Shape for Vec<T>`? It cannot be a fixed dictionary, because what
it does depends on `T`. It is a *function from dictionaries to dictionaries*:
give it the dictionary for `T`, and it builds the one for `Vec<T>`:

```rust
/// `impl<T: Shape> Shape for Vec<T>` would be a *function from dictionaries to
/// dictionaries*: given the dictionary for `T`, build the one for `Vec<T>`.
/// Here the result holds the dictionary for `T` and uses it on every element.
pub struct VecShapeDict<'d, T> {
    item: &'d ShapeDict<T>,
}

impl<T> VecShapeDict<'_, T> {
    fn area(&self, shapes: &[T]) -> f64 {
        shapes.iter().map(|s| (self.item.area)(s)).sum()
    }
}

fn vec_dict<T>(item: &ShapeDict<T>) -> VecShapeDict<'_, T> {
    VecShapeDict { item }
}
```

That is the line "total area 14": the dictionary for `Vec<Square>` was built
from the dictionary for `Square`. Keep this in mind for the next section: a
plain impl is a fixed dictionary, and an impl with conditions builds its
dictionary from the dictionaries of its conditions.

### Where the dictionary goes

Rust does not actually pass dictionaries to generic functions. It
*monomorphizes*: it compiles a separate copy of `describe` for every type it is
used with, `describe::<Circle>` and `describe::<Square>`, and in each copy the
dictionary is known at compile time, so the calls go directly to the right
methods and the dictionary disappears. A `&Circle` is just a pointer: 8 bytes on
a 64-bit target, as the output shows.

A trait object keeps the dictionary. A `&dyn Shape` is two pointers, one to the
data and one to a table of the impl's methods (a *vtable*, which is exactly our
dictionary), hence 16 bytes. Static dispatch and `dyn` are the two ends of the
same idea: the dictionary resolved at compile time, or carried at run time.

The frameworks of this book sit in between, and the last part of the program
shows how. `erase` turns a value of any `T: Shape` into a box and *one* function
pointer:

```rust
/// Erasure keeps one entry of the dictionary: a function pointer created here,
/// where `T: Shape` is known, that no longer mentions `T` in its type.
type Erased = (Box<dyn Any>, fn(&dyn Any) -> String);

fn erase<T: Shape + 'static>(shape: T) -> Erased {
    let show: fn(&dyn Any) -> String = |any| describe(any.downcast_ref::<T>().unwrap());
    (Box::new(shape), show)
}
```

The closure is created where `T: Shape` is known, so it can call `describe::<T>`;
but its type, `fn(&dyn Any) -> String`, no longer mentions `T`. It is one entry
of the dictionary, specialized and frozen into a function pointer. This is what
`MakeErasedHandler` does in Chapter 8: inside `get`, where
`H: Handler<T, S>` is known, it stores
`into_route: fn(H, S) -> Route`, a function pointer that already knows the impl
the compiler found. After that, the router holds handlers of many types with no
`T` anywhere.

Bevy makes the other choice and keeps a whole dictionary. A schedule stores its
systems as `Box<dyn System>` (Chapter 11). The boxed value is a
`FunctionSystem<Marker, F>`, a type that still mentions the marker, but behind
`dyn` nobody can see it any more: what travels with the box is the vtable of the
`System` impl for that type, with an entry for each method (`initialize`,
`run`, `access`, ...). axum needs only one operation on an erased handler
(turn it into a route), so one function pointer is enough; a Bevy system is
asked several things over its life, so it keeps the full table. Both are the
same move: resolve the impl while its types are known, then keep only the
functions it provides.

## Impls are rules

Now for the main idea. Look at an impl with a `where` clause and read it as a
sentence. `impl<T: Show> Show for Vec<T>` says: *if `T` implements `Show`, then
`Vec<T>` implements `Show`.* That is a rule of logic, with a premise (`T: Show`)
and a conclusion (`Vec<T>: Show`). An impl without conditions, such as
`impl Show for i32`, is a rule with no premises: a *fact*.

Here are four impls of a small trait (`code/examples/ch16_proofs_as_values.rs`).
Besides `show`, each impl has a function `proof` that records which rule it is
and then asks the impls of its premises to do the same:

```rust
pub trait Show {
    fn show(&self) -> String;

    /// The proof that `Self: Show`, one line per rule used.
    fn proof(depth: usize, lines: &mut Vec<String>);
}

/// One line of a proof: the goal, and the rule that proves it.
fn step<T: ?Sized>(depth: usize, rule: &str, lines: &mut Vec<String>) {
    let goal = format!("{}Show({})", "  ".repeat(depth), short_type_name::<T>());
    lines.push(format!("{goal:<28} by {rule}"));
}
```

```rust
// Facts: rules without conditions.
impl Show for i32 {
    fn show(&self) -> String {
        self.to_string()
    }
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(i32)", lines);
    }
}

impl Show for String {
    fn show(&self) -> String {
        format!("{self:?}")
    }
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(String)", lines);
    }
}

// Rules with conditions: the `where` clause becomes the premises.
impl<T: Show> Show for Vec<T> {
    fn show(&self) -> String {
        let items: Vec<String> = self.iter().map(Show::show).collect();
        format!("[{}]", items.join(", "))
    }
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(Vec<T>) if Show(T)", lines);
        T::proof(depth + 1, lines);
    }
}

impl<A: Show, B: Show> Show for (A, B) {
    fn show(&self) -> String {
        format!("({}, {})", self.0.show(), self.1.show())
    }
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show((A, B)) if Show(A), Show(B)", lines);
        A::proof(depth + 1, lines);
        B::proof(depth + 1, lines);
    }
}
```

Written as rules, without the Rust syntax, the four impls are:

```text
Show(i32)
Show(String)
Show(Vec<T>)    if Show(T)
Show((A, B))    if Show(A) and Show(B)
```

Rules of this form, a conclusion and a list of premises, all of them simple
facts about types, are known in logic as *Horn clauses*. A program made of them
is a *logic program*, the kind you write in Prolog. Rust's trait system is one:
the impls are the program, and every time you use a trait at a type, you ask a
question.

Suppose you call `.show()` on a `Vec<(i32, String)>`. The question is
`Show(Vec<(i32, String)>)`, and the compiler answers it by searching for a
proof. Which conclusion matches the question? Only the `Vec<T>` rule, with
`T = (i32, String)`. Its premise becomes the next question,
`Show((i32, String))`, which only the pair rule matches, and its two premises
are facts. Before running the program, try writing that proof as a tree, then
compare:

```rust
let value = vec![(1, "one".to_string()), (2, "two".to_string())];
println!("{}", value.show());

let mut lines = Vec::new();
<Vec<(i32, String)> as Show>::proof(0, &mut lines);
for line in lines {
    println!("{line}");
}
```

```text
[(1, "one"), (2, "two")]
Show(Vec<(i32, String)>)     by Show(Vec<T>) if Show(T)
  Show((i32, String))        by Show((A, B)) if Show(A), Show(B)
    Show(i32)                by Show(i32)
    Show(String)             by Show(String)
```

The indented lines are the proof the compiler built, printed by the impls it
chose. They are also, in the dictionary view of the previous section, the
recipe for building the dictionary of `Vec<(i32, String)>`: take the pair
constructor, feed it the dictionaries of `i32` and `String`, and feed the result
to the `Vec` constructor. The code that runs when you call `value.show()` (the
first line of output) is assembled from exactly these impls, in exactly this
shape. *A proof that a type implements a trait and the implementation itself are
the same thing.*

There is one important difference from Prolog. A Prolog system, when several
rules match a question, tries them one after the other and backtracks when one
fails. Rust's trait solver does not choose between several proofs of the same
question. If more than one rule could apply and nothing in the program decides
between them, it stops and reports the ambiguity. We will see the error it
produces, and why this strictness is a feature, in a moment.

### When there is no proof

The same picture explains the most common trait error, E0277. Take the three
rules for `i32`, `Vec<T>` and pairs, but no rule for floating-point numbers
(`code/compile_fail/ch16_failed_proof.rs`):

```rust
impl Show for i32 {
    fn show(&self) -> String {
        self.to_string()
    }
}

impl<T: Show> Show for Vec<T> {
    fn show(&self) -> String {
        let items: Vec<String> = self.iter().map(Show::show).collect();
        format!("[{}]", items.join(", "))
    }
}

impl<A: Show, B: Show> Show for (A, B) {
    fn show(&self) -> String {
        format!("({}, {})", self.0.show(), self.1.show())
    }
}
```

and ask for a proof that a vector of pairs of an integer and a float can be
shown:

```rust
fn print<T: Show>(value: &T) -> String {
    value.show()
}

pub fn caller() -> String {
    print(&vec![(1, 2.5)])
}
```

Before reading the diagnostic, draw the proof tree you would expect, and mark
the leaf where it breaks.

```text
error[E0277]: the trait bound `{float}: Show` is not satisfied
  --> compile_fail/ch16_failed_proof.rs:37:11
   |
37 |     print(&vec![(1, 2.5)])
   |     ----- ^^^^^^^^^^^^^^^ the trait `Show` is not implemented for `{float}`
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `Show` is implemented for `i32`
  --> compile_fail/ch16_failed_proof.rs:11:1
   |
11 | impl Show for i32 {
   | ^^^^^^^^^^^^^^^^^
note: required for `(i32, {float})` to implement `Show`
  --> compile_fail/ch16_failed_proof.rs:24:24
   |
24 | impl<A: Show, B: Show> Show for (A, B) {
   |                  ----  ^^^^     ^^^^^^
   |                  |
   |                  unsatisfied trait bound introduced here
   = note: 1 redundant requirement hidden
   = note: required for `Vec<(i32, {float})>` to implement `Show`
note: required by a bound in `print`
  --> compile_fail/ch16_failed_proof.rs:32:13
   |
32 | fn print<T: Show>(value: &T) -> String {
   |             ^^^^ required by this bound in `print`
```

The first line names the leaf: `{float}: Show` has no proof. (`{float}` is the
compiler's name for "a floating-point type not decided yet": the literal `2.5`
could still become an `f32` or an `f64`.) The help lists the rules that do
exist for leaves of this kind. Then the notes climb back up the tree:
"required for `(i32, {float})` to implement `Show`", pointing at the pair rule
and at its premise `B: Show` ("unsatisfied trait bound introduced here"); then,
after one hidden step, "required for `Vec<(i32, {float})>` to implement
`Show`"; and finally the question itself, which came from the bound on `print`.

So a trait error is a failed proof search, printed from the failing leaf back to
the root. Every "required for ... to implement ..." note is one rule on the path.
When a diagnostic in a framework looks long, this is how to read it: find the
first line (the leaf that has no proof) and the last one (the question your code
asked); the notes in between are the rules that connect them. This works
because at every step on the path exactly one rule applied, so the compiler
could follow it down. When the question contains an unknown that the compiler
could not settle, as with the curried handler of Chapter 15 (whose tag was
still `_`), the diagnostic may stop at the top instead, and you have to do the
descent yourself.

## The handler rules

Every framework of this book is such a logic program. Here are the impls of
mini-axum's handler machinery (Chapter 8), each written as a rule in Rust's own
notation, with the conclusion first:

```text
F: Handler<((),), S>          if F: FnOnce() -> Fut, Fut: Future<Output = R>,
                                 R: IntoResponse
F: Handler<(M, T1), S>        if F: FnOnce(T1) -> Fut, ..., T1: FromRequest<S, M>
F: Handler<(M, T1, T2), S>    if F: FnOnce(T1, T2) -> Fut, ...,
                                 T1: FromRequestParts<S>, T2: FromRequest<S, M>
...                              (one rule per arity, up to sixteen)
T: Handler<IntoResponseHandler, S>
                              if T: IntoResponse + Clone + Send + Sync + 'static
T: FromRequest<S, ViaParts>   if T: FromRequestParts<S>
Method: FromRequestParts<S>
String: FromRequest<S, ViaRequest>
```

When you write `get(echo)` with `async fn echo(Method(m): Method, body: String)`,
the question is `echo: Handler<?T, ()>`, where `?T` is unknown. The search is
shown in the figure below. The value rule and the rules for the wrong arities
fail at once (`echo` is not a response, and it takes two arguments). The arity-2
rule matches, which fixes `T1 = Method` and `T2 = String` from the signature and
leaves two premises. The first is a fact. The second, `String: FromRequest<(), ?M>`,
has two candidate rules: the `ViaParts` rule, which fails because `String` is not
a parts extractor, and the `ViaRequest` fact, which holds. So `?M = ViaRequest`,
and the answer is `?T = (ViaRequest, Method, String)`, the third line of the
output at the start of the chapter.

![The search for the tag of `echo`. Dashed edges lead to rules that fail; the other arities fail like arity 0. The marker is decided by the only rule that proves that `String` is a request extractor.](../images/ch16-proof-tree.svg)

Notice the role of `M`. It appears in the rule's conclusion, but nothing in the
question fixes it: its value comes from proving a premise. In logic programming
this is a familiar idiom: a rule returns a result through one of its arguments.
The marker is not an input to the search; it is an *output*, a record of which
rule proved the last argument.

## Coherence makes the proof unique

Chapter 6 introduced the overlap check: two impls of a trait may not have
conclusions that could match the same type. In the language of rules, this says
that *no question whose types are all known is ever matched by two rules*. At
each step of a search for such a question, at most one rule applies, so there is
at most one proof. (A question with an unknown, such as
`String: FromRequest<(), ?M>` above, may match several rules; how the compiler
copes with that is the subject of the section on inference below.)

Why insist on that? Because the proof *is* the implementation. If
`Show(Vec<i32>)` had two proofs, there would be two different `show` functions
for `Vec<i32>`, and which one ran would depend on which proof the compiler
happened to find first: on the order of the files, or on which crates were
compiled together. Coherence rules that out. The meaning of `value.show()` is
determined by the program, not by the search. (The orphan rules, discussed at
the end of the chapter, extend this guarantee from one crate to every
combination of crates.)

The picture also explains why Chapter 4 needed a trick to get "use `Display` if
there is one, else `Debug`". That is a request for *two* proofs of the same
question, with a priority between them, and the trait solver has no notion of
priority. Autoref specialization does not change that: each tier is an impl of a
*different* trait for a *different* receiver type (`&W<T>`, `&&W<T>`, `W<T>`),
so every question still has at most one proof. The priority comes from outside
the solver, from the order in which method lookup tries receiver types.

This is also why the frameworks need tags at all. Without the tag, the rules for
arity 1 and arity 2 would both conclude `F: Handler<S>`, two rules for the same
question (E0119 in Chapter 6). With the tag, their conclusions are
`F: Handler<(M, T1), S>` and `F: Handler<(M, T1, T2), S>`, which can never match
the same question, because a pair is not a triple.

## Tags are proofs

Go back to the output at the start of the chapter and read each tag as the
proof it records:

- `((),)`: proved by the arity-0 rule. No premises about arguments.
- `(ViaParts, Path<u32>)`: the arity-1 rule, whose one argument `Path<u32>` was
  proved to be a `FromRequest` *via* the rule that turns parts extractors into
  request extractors.
- `(ViaRequest, Method, String)`: the arity-2 rule; the last argument is a
  genuine body extractor.
- `(ViaParts, State<AppState>, ApiKey)`: the arity-2 rule, with `ApiKey`, an
  extractor defined in the example itself, proved via the parts rule.
- `IntoResponseHandler`: the value rule.

The Bevy markers read the same way. `(IsFunctionSystem, fn(ResMut<'_, Time>))`
says: proved by the `IntoSystem` rule for functions of system parameters, whose
own premise was proved by the `SystemParamFunction` rule for one parameter,
`ResMut<'_, Time>`. The `'_` stands for a lifetime that `type_name` does not
spell out. What the marker records is the parameter *types*; that the function
accepts them with whatever lifetimes a run produces is a separate premise, the
subject of Chapter 11's double bound. `setup`'s marker names the other rule,
`IsExclusiveFunctionSystem`. And Chapter 15's curried tags are complete
derivations: `More<(Int, More<(Remaining, Done)>)>` lists every rule application
from the top of the proof to the bottom.

There is a well-known correspondence in logic and programming languages, often
called *propositions as types* or the Curry–Howard correspondence, under which a
proof can itself be treated as a piece of data. The tags are a small, practical
instance of it: a summary of a proof, turned into a type. Turning it into a type
is what makes it useful. Different proofs give different tags, and different tags
give rules whose conclusions cannot match the same question. So the tag is
simultaneously the evidence of how a function was accepted and the device that
keeps the rules coherent.

Each library records as much of the proof as it needs, and no more. axum's `M`
records one bit (body or parts) because that is the only choice that two rules
could otherwise share. Bevy's marker records the parameter list, because it must
keep apart the `SystemParamFunction` rules of every arity, and for each arity
the rule with an `In<T>` input from the rule without one. The curried tag records
everything, because its two rules recur.

## Inference by unique candidate

How does the compiler *find* the tag, if nobody writes it? Not by any
declaration. In Haskell (with a language extension that GHC supports), a type
class with several parameters can declare a *functional dependency*, which tells
the compiler that one parameter is determined by another (the idea is from
Mark P. Jones, "Type Classes with Functional Dependencies", ESOP 2000).
Rust has no such declaration for trait parameters. The closest thing is an
associated type: in `Append<Rhs>` of Chapter 15, `Output` is determined by the
impl, and the compiler may compute it. But a tag cannot be an associated type,
because it must appear in the impl's conclusion to keep the rules apart.

So the compiler infers tags by a simpler principle. It looks at the rules whose
conclusion could match the question. If exactly one can apply, it commits to
that rule and learns the unknown types from it. This is *inference by unique
candidate*, and it is what we followed step by step for `echo`. It has two
consequences, both of which you can trigger on purpose.

### Two candidates

First, when two rules apply, inference stops. Here a trait has two impls for
`i32`, distinguished by a tag (`code/compile_fail/ch16_two_candidates.rs`):

```rust
pub struct Short;
pub struct Long;

pub trait Describe<Format> {
    fn describe(&self) -> String;
}

impl Describe<Short> for i32 {
    fn describe(&self) -> String {
        format!("{self}")
    }
}

impl Describe<Long> for i32 {
    fn describe(&self) -> String {
        format!("the integer {self}")
    }
}

fn print<Format, T: Describe<Format>>(value: T) -> String {
    value.describe()
}

pub fn caller() -> String {
    print(5)
}
```

Before reading on: the call `print(5)` mentions neither `Short` nor `Long`. What
should the compiler do?

```text
error[E0283]: type annotations needed
  --> compile_fail/ch16_two_candidates.rs:30:5
   |
30 |     print(5)
   |     ^^^^^ - type must be known at this point
   |     |
   |     cannot infer type of the type parameter `Format` declared on the function `print`
   |
note: multiple `impl`s satisfying `i32: Describe<_>` found
  --> compile_fail/ch16_two_candidates.rs:13:1
   |
13 | impl Describe<Short> for i32 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
19 | impl Describe<Long> for i32 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `print`
  --> compile_fail/ch16_two_candidates.rs:25:21
   |
25 | fn print<Format, T: Describe<Format>>(value: T) -> String {
   |                     ^^^^^^^^^^^^^^^^ required by this bound in `print`
help: consider specifying the generic arguments
   |
30 |     print::<Format, i32>(5)
   |          +++++++++++++++
```

It refuses to choose. "cannot infer type of the type parameter `Format`" names
the unknown; "multiple `impl`s satisfying `i32: Describe<_>` found" lists the two
rules that could prove the premise; "required by a bound in `print`" says where
the question came from. Nothing is wrong with either impl, and both proofs exist:
that is exactly the problem. The help suggests naming the type, which is how you
pick a proof by hand (`print::<Long, _>(5)`, Exercise 4).

### A new impl elsewhere

The second consequence is more surprising. Here is a tiny framework in the style
of axum, with the two extractor traits, the `ViaParts` rule and a one-argument
handler rule (`code/examples/ch16_unique_candidate_before.rs`):

```rust
pub enum ViaParts {}
pub enum ViaBody {}

pub trait FromParts {}
pub trait FromBody<M> {}

/// Every parts extractor can be used where a body extractor is expected.
impl<T: FromParts> FromBody<ViaParts> for T {}

pub trait Handler<T> {}
impl<F, M, A> Handler<(M, A)> for F
where
    F: Fn(A),
    A: FromBody<M>,
{
}

fn route<T, H: Handler<T>>(_: H) -> String {
    type_name::<T>().replace("ch16_unique_candidate_before::", "")
}
```

and an extractor that reads the request's parts:

```rust
pub struct Token;
impl FromParts for Token {}
```

A handler that takes a `Token` compiles, and the tag records the `ViaParts`
rule:

```rust
println!("{}", route(|_: Token| {}));
```

```text
(ViaParts, Token)
```

Now someone, perhaps in another module, perhaps in a new release of a crate you
depend on, decides that a `Token` can also be read from the body, and adds one
impl (`code/compile_fail/ch16_unique_candidate_after.rs` is the same program
plus these lines):

```rust
// Added later, in another module: `Token` can now also be read from the body.
impl FromBody<ViaBody> for Token {}
```

The call is unchanged:

```rust
pub fn caller() -> &'static str {
    route(|_: Token| {})
}
```

and it no longer compiles:

```text
error[E0283]: type annotations needed
  --> compile_fail/ch16_unique_candidate_after.rs:36:5
   |
36 |     route(|_: Token| {})
   |     ^^^^^ ------------- type must be known at this point
   |     |
   |     cannot infer type of the type parameter `T` declared on the function `route`
   |
note: multiple `impl`s satisfying `Token: FromBody<_>` found
  --> compile_fail/ch16_unique_candidate_after.rs:12:1
   |
12 | impl<T: FromParts> FromBody<ViaParts> for T {}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
31 | impl FromBody<ViaBody> for Token {}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: required for `{closure@compile_fail/ch16_unique_candidate_after.rs:36:11: 36:21}` to implement `Handler<(_, Token)>`
  --> compile_fail/ch16_unique_candidate_after.rs:15:15
   |
15 | impl<F, M, A> Handler<(M, A)> for F
   |               ^^^^^^^^^^^^^^^     ^
...
18 |     A: FromBody<M>,
   |        ----------- unsatisfied trait bound introduced here
note: required by a bound in `route`
  --> compile_fail/ch16_unique_candidate_after.rs:22:16
   |
22 | fn route<T, H: Handler<T>>(_: H) -> &'static str {
   |                ^^^^^^^^^^ required by this bound in `route`
help: consider specifying the generic arguments
   |
36 |     route::<(M, Token), _>(|_: Token| {})
   |          +++++++++++++++++
```

Read it from the bottom. `route` requires `H: Handler<T>`; the only handler rule
needs `A: FromBody<M>` (the note "unsatisfied trait bound introduced here"
points at that premise); and for `Token: FromBody<_>` there are now two rules,
listed under "multiple `impl`s satisfying". Before the new impl, the `ViaParts`
rule was the unique candidate and `M` was inferred from it. Now both apply, so
`M`, and with it the tag `T`, cannot be inferred. Every handler in the program
that takes a `Token` as its last argument breaks in the same way, far from the
line that changed.

This is the trade-off at the heart of the pattern. Frameworks use inference by
unique candidate so that you never write a tag, and the price is that the set of
impls is part of every call's meaning. An impl that adds a second way to prove
something users already rely on is a breaking change, even though it adds
capability and removes nothing. In axum, this is why a type should not implement
both extractor traits (Chapter 8 shows the same E0283 with mini-axum). For a
library author, the lesson is to treat new impls of a framework's extractor
traits for existing types as carefully as changes to a function's signature.

## Variadics as a finite approximation

The rules give a precise way to say what the arity cap of Chapter 15 is. The
rule a framework would like to have is one rule for every list of argument
types. Rust's rules are generic over a fixed number of types, so a library
writes one rule per length, from 0 to N, with a macro (Chapter 13). That is a
finite list standing in for an infinite family, and the cap is where the list
ends.

Written as rules, the per-arity approach is a list of rules that must stop
somewhere:

```text
F: Handler<(M, T1), S>              if F: FnOnce(T1) -> Fut, ..., T1: FromRequest<S, M>
F: Handler<(M, T1, T2), S>          if F: FnOnce(T1, T2) -> Fut, ...
F: Handler<(M, T1, T2, T3), S>      if F: FnOnce(T1, T2, T3) -> Fut, ...
...                                 (the macro stops at sixteen)
```

The two escapes of Chapter 15 are what logic programmers do with lists. A list
is defined by two rules: the empty list, and an element in front of a list.
Curried handlers and heterogeneous lists encode the arguments as such a list,
built from pairs, so that two rules cover every length:

```text
H: Curried<Done>              if H: Into<i64>
F: Curried<More<(A, M)>>      if F: FnOnce(A) -> G, A: FromCtx, G: Curried<M>

HNil: Append<R>               with Output = R
HCons<H, T>: Append<R>        if T: Append<R>, with Output = HCons<H, T::Output>
```

The second rule of each pair has a premise of the same form as its conclusion,
one size smaller. That is recursion, and it is why two rules suffice. The cap
does not disappear; it becomes the depth to which the compiler is willing to
search (the recursion limit), and it reappears wherever lists must be turned
back into tuples or function signatures, which are not built from pairs.

## Open rules and closed rules

Who may add rules to a framework's program? There is a classic way to frame the
question, known as the *expression problem* (a name usually credited to Philip
Wadler, from 1998): in a system of data and operations, can you add new kinds of
data, and new operations, without changing existing code? For the handler
pattern, the "data" are the extractors and the "operations" are the shapes of
handler the framework accepts.

New extractors are open: any crate can add one. `ApiKey`, in the program at the
start of the chapter, is an extractor for mini-axum written in another crate:

```rust
/// An extractor written in this crate, for a trait of another crate: allowed,
/// because the type is ours.
pub struct ApiKey(pub String);

impl<S: Send + Sync> FromRequestParts<S> for ApiKey {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        match parts.header("x-api-key") {
            Some(key) => Ok(ApiKey(key.to_string())),
            None => Err((StatusCode::UNAUTHORIZED, "missing key")),
        }
    }
}
```

The impl is accepted because `ApiKey` is a local type, and the tag of `admin`
shows that the compiler used it like any built-in extractor.

New kinds of handler are closed. Suppose you want handlers that take the raw
request, and try to add a rule for them, with a tag of your own
(`code/compile_fail/ch16_new_handler_shape.rs`):

```rust
/// Our own tag: handlers that take the raw request.
pub enum RawRequest {}

impl<F, S> Handler<RawRequest, S> for F
where
    F: FnOnce(Request) -> Response + Clone + Send + Sync + 'static,
{
    type Future = Ready<Response>;

    fn call(self, req: Request, _state: S) -> Self::Future {
        ready(self(req))
    }
}
```

```text
error[E0210]: type parameter `F` must be covered by another type when it appears before the first local type (`RawRequest`)
  --> compile_fail/ch16_new_handler_shape.rs:12:6
   |
12 | impl<F, S> Handler<RawRequest, S> for F
   |      ^ uncovered type parameter
   |
   = note: implementing a foreign trait is only possible if at least one of the types for which it is implemented is local,
           and no uncovered type parameters appear before that first local type
   = note: in this case, 'before' refers to the following order: `impl<..> ForeignTrait<T1, ..., Tn> for T0`,
           where `T0` is the first and `Tn` is the last
```

E0210 is the orphan rule of Chapter 6, and the notes state it precisely. An
impl of a foreign trait, written `impl<..> ForeignTrait<T1, ..., Tn> for T0`,
needs a local type among `T0, T1, ..., Tn`, and *no uncovered type parameter
before it*. Our tag `RawRequest` is local, but it is `T1`, and `T0` is `F`, a
bare type parameter ("uncovered": not inside any local type), which comes
first. The reason is coherence across crates: if this impl were allowed, another
crate could write the same kind of impl with its own tag for the same `F`, and
mini-axum itself could later add rules that match the same closures. The rule
stated in these notes comes from Rust's RFC 2451 ("re-rebalancing coherence"),
which refined RFC 1023.

So the extractors of a framework are open and its handler shapes are closed:
only the framework's crate can add rules for `F: Handler<..>`. You can still
add a shape from outside by wrapping the function in a local type, which makes
`T0` local; Exercise 5 does it.

## Common confusions

- **"Rust passes dictionaries to generic functions, like Haskell."** Not for
  generics: monomorphization makes a copy per type and resolves every call at
  compile time. Only `dyn Trait` carries a dictionary (the vtable) at run time.
- **"The trait solver tries every impl and picks the best one."** There is no
  "best". If more than one impl can apply and nothing decides between them, the
  result is an error (E0283), not a choice.
- **"Tags exist at run time."** They are types that only the compiler sees.
  `PhantomData<fn() -> T>` (Chapter 6) lets a struct mention one without storing
  anything.
- **"Adding an impl can only make more programs compile."** It can also make a
  unique candidate stop being unique, and break calls that never mention the new
  impl.
- **"A type parameter and an associated type are interchangeable."** An
  associated type is determined by the impl, so the compiler may compute it; a
  type parameter is part of the question. Tags must be type parameters, because
  they must keep impls apart.
- **"My own tag type makes the impl local."** The orphan rule looks at the
  order: an uncovered type parameter in the `Self` position comes before any
  local type in the trait's parameters (E0210).

## Summary

- A trait bound is, conceptually, a dictionary of the impl's functions.
  Monomorphization resolves it at compile time; `dyn` carries it as a vtable;
  erasure in the frameworks keeps one entry of it as a function pointer.
- Every impl is a rule: its `where` clause gives the premises, its header the
  conclusion. Impls without conditions are facts.
- Using a trait at a type asks a question; the compiler answers by building a
  proof from the rules, and the proof is the implementation that runs. A trait
  error (E0277) is a failed search, printed from the missing leaf back to the
  question.
- Coherence (no overlapping impls) means at most one rule per question whose
  types are known, so at most one proof, so the program's meaning does not
  depend on the search.
- Tags are summaries of proofs turned into types: different proofs, different
  tags, non-overlapping rules. axum's tag records the arity and how the last
  argument was extracted; Bevy's records the parameter list; curried tags record
  every step.
- Rust infers tags by unique candidate, not by declared dependencies. Two
  candidates give E0283, and a new impl elsewhere can create a second candidate
  and break calls that did not change.
- Extractors are open to other crates; handler shapes are closed by the orphan
  rule (E0210), unless wrapped in a local type.

## Exercises

1. Extend the dictionary example with a dictionary for pairs: the area of
   `(A, B)` is the sum of the two areas, and its name joins the two names. Write
   the *dictionary constructor* that builds it.
   *Hint:* like `vec_dict`, it takes dictionaries and returns a dictionary; this
   one takes two.
2. Add a rule `impl<T: Show> Show for Option<T>` to the proof program and predict
   the proof printed for `Option<Vec<i32>>` before running it.
   *Hint:* one line per rule used, indented by depth; the facts are at the bottom.
3. Predict the mini-axum tag of
   `async fn update(State(_): State<AppState>, Path(id): Path<u32>, body: String)`
   and check it with `tag_of`.
   *Hint:* which rule handles three arguments, and how is the last one proved?
4. Make `ch16_two_candidates.rs` compile by choosing each of the two proofs in
   turn, and make `ch16_unique_candidate_after.rs` compile without removing the
   new impl.
   *Hint:* when inference cannot choose the tag, you can name it with a turbofish.
5. Mini-axum will not let another crate add `impl<F, S> Handler<RawRequest, S>
   for F`. Write a new kind of handler (one that takes the raw `Request`) from
   outside the crate anyway, and use it in a router.
   *Hint:* the orphan rule needs a local type before any uncovered type
   parameter. What if `Self` is a local struct that wraps the function?
