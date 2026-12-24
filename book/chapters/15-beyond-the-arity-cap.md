# Chapter 15 · Beyond the Arity Cap: Currying and Heterogeneous Lists

Every framework in this book has a number written somewhere in its source: the
largest number of arguments a handler may take. axum and Bevy stop at sixteen,
the standard library's tuple impls at twelve, and the `extractor_framework!`
macro of Chapter 14 at twelve too. Most of the time nobody notices. Then one
day a handler grows a thirteenth argument.

Here is that day, with the framework of Chapter 14 and a context that hands out
numbers (`code/compile_fail/ch15_thirteen_arguments.rs`). Before you read the
diagnostic below: every argument is the same extractor `N`, which works fine in
a handler of twelve arguments. What do you expect the compiler to say?

```rust
pub fn caller() -> i64 {
    #[rustfmt::skip]
    let sum13 = |N(a): N, N(b): N, N(c): N, N(d): N, N(e): N, N(f): N, N(g): N,
                 N(h): N, N(i): N, N(j): N, N(k): N, N(l): N, N(m): N| {
        a + b + c + d + e + f + g + h + i + j + k + l + m
    };
    run(sum13, (1..=13).collect())
}
```

The compiler rejects it:

```text
error[E0277]: `{closure@compile_fail/ch15_thirteen_arguments.rs:32:17: 33:71}` is not a handler for this framework
  --> compile_fail/ch15_thirteen_arguments.rs:36:9
   |
36 |     run(sum13, (1..=13).collect())
   |     --- ^^^^^ unsatisfied trait bound
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `NumbersHandler<_>` is not implemented for closure `{closure@compile_fail/ch15_thirteen_arguments.rs:32:17: 33:71}`
  --> compile_fail/ch15_thirteen_arguments.rs:32:17
   |
32 |       let sum13 = |N(a): N, N(b): N, N(c): N, N(d): N, N(e): N, N(f): N, N(g): N,
   |  _________________^
33 | |                  N(h): N, N(i): N, N(j): N, N(k): N, N(l): N, N(m): N| {
   | |______________________________________________________________________^
   = note: every argument must implement the framework's extractor trait, the result must convert into its output type, and there can be at most twelve arguments
note: required by a bound in `run`
  --> compile_fail/ch15_thirteen_arguments.rs:25:14
   |
25 | fn run<T, H: NumbersHandler<T>>(handler: H, values: Vec<i64>) -> i64 {
   |              ^^^^^^^^^^^^^^^^^ required by this bound in `run`
```

Nothing is wrong with any single argument. The closure simply has a shape for
which no impl exists: `extractor_framework!` wrote impls for zero to twelve
arguments, and a closure of thirteen matches none of them. The first note,
which the framework attached to its handler trait with
`#[diagnostic::on_unimplemented]` (Chapter 2), says so plainly: "there can be at
most twelve arguments".

This chapter is about removing that limit. It shows two techniques, which rest
on the same idea: stop treating a function's arguments as one flat tuple, and
give them a structure that is defined recursively, so that two impls can cover
every length. The first technique applies the idea to the *function*
(currying); the second to the *values* (heterogeneous lists, which is how the
warp web framework combines what its filters extract).

**In this chapter you will learn:**
- why every tuple-dispatch library has an arity cap, and what removing it requires
- how to write a function of many arguments as a chain of functions of one
  argument, and why two impls then cover every arity
- how the tag of such a handler records every step of the compiler's search
- what curried handlers cost: call syntax, diagnostics and the recursion limit
- what a heterogeneous list is, and how one recursive impl appends lists of any
  length
- how warp combines the values its filters extract, and a mini-warp built on the
  same idea
- why the cap comes back where lists meet tuples and function signatures

## Why there is a cap

Recall the rule that a framework like the one of Chapter 7 wants to state. In
words: *for every number n and for all types A1 to An, a function `F` is a
handler if `F: FnOnce(A1, ..., An) -> R` and every `Ai` is an extractor.* The
trouble is the "for every number n and for all types A1 to An". An impl can be
generic over any number of type parameters, but the number is fixed when you
write the impl: `impl<F, A1, A2> Handler<(A1, A2)> for F` is about exactly two.
Rust has no way to write "for every list of types" (that would be *variadic
generics*, which the language does not have; Chapter 18 looks at their status).

So libraries do the next best thing: they write the rule once for each n from 0
to some N, using a macro (Chapter 13). That is a finite list of impls, and its
length is the cap. A handler of N + 1 arguments matches none of them, exactly as
in the program above.

To go past the cap without writing more impls, we need a different shape for
the problem: one where a *finite* number of impls covers *every* length. You
already know such a shape from ordinary data structures. A linked list is either
empty, or one element followed by a list. Code that handles those two cases
handles lists of every length, because a long list is just the second case
applied many times. The two techniques of this chapter bring that shape to
types: one to the function, one to the values.

## Currying: one argument at a time

A function of three arguments can be seen as a function of one argument that
returns a function of the remaining two, which in turn is a function of one
argument that returns a function of one argument. Closures make this easy to
write (`code/examples/ch15_curried_by_hand.rs`):

```rust
// The usual way: one closure, three arguments.
let volume = |w: i64, h: i64, d: i64| w * h * d;

// The curried way: each closure takes one argument and returns the next
// closure. `move` copies the captured arguments into the inner closures.
let curried = |w: i64| move |h: i64| move |d: i64| w * h * d;

println!("volume(2, 3, 4)     = {}", volume(2, 3, 4));
println!("curried(2)(3)(4)    = {}", curried(2)(3)(4));

// Partial application comes for free: fix the first two arguments.
let floor_of_six = curried(2)(3);
println!("floor_of_six(10)    = {}", floor_of_six(10));
```

```text
volume(2, 3, 4)     = 24
curried(2)(3)(4)    = 24
floor_of_six(10)    = 60
```

`curried` takes `w` and returns a closure; that closure takes `h` and returns
another closure; that one takes `d` and computes the volume. Calling it is three
calls in a row, `curried(2)(3)(4)`. As a bonus, stopping early gives you a
function with some arguments already fixed: `curried(2)(3)` is a function of the
depth alone.

This transformation has a name: *currying*, after the logician Haskell Curry. A
function of n arguments and a chain of n functions of one argument carry the same
information; you can always convert one into the other.

The `move` keywords are not decoration. Each inner closure uses the arguments of
the closures around it, and it outlives the call that received them: `curried(2)`
returns, and `w` would be gone, while the returned closure still needs it.
`move` makes the inner closure take its own copy. Without it
(`code/compile_fail/ch15_missing_move.rs`):

```rust
pub fn caller() -> i64 {
    let curried = |w: i64| |h: i64| w * h;
    curried(2)(3)
}
```

the compiler rejects the program:

```text
error[E0373]: closure may outlive the current function, but it borrows `w`, which is owned by the current function
 --> compile_fail/ch15_missing_move.rs:7:28
  |
7 |     let curried = |w: i64| |h: i64| w * h;
  |                            ^^^^^^^^ - `w` is borrowed here
  |                            |
  |                            may outlive borrowed value `w`
  |
note: closure is returned here
 --> compile_fail/ch15_missing_move.rs:7:28
  |
7 |     let curried = |w: i64| |h: i64| w * h;
  |                            ^^^^^^^^^^^^^^
help: to force the closure to take ownership of `w` (and any other referenced variables), use the `move` keyword
  |
7 |     let curried = |w: i64| move |h: i64| w * h;
  |                            ++++
```

Read it from the top. "closure may outlive the current function, but it borrows
`w`": the *current function* here is the outer closure, whose parameter `w`
lives only as long as one call of it. The label "`w` is borrowed here" points at
the use of `w` inside the inner closure, and "may outlive borrowed value `w`"
points at the inner closure itself. The note "closure is returned here" gives the
reason it outlives `w`: it is the outer closure's return value. The help shows
the fix we already used. Every curried handler in this chapter has a `move` in
front of each inner closure for this reason.

## Two impls for every arity

Now let us make curried functions into handlers. We need a context and
extractors, as in Chapter 7. To keep the focus on the shape of the impls, the
context is a list of numbers read from left to right
(`code/examples/ch15_curried.rs`):

```rust
/// The context: a list of numbers, read from left to right.
pub struct Ctx {
    args: Vec<i64>,
    next: usize,
}

/// An extractor builds a value from the context.
pub trait FromCtx: Sized {
    fn from_ctx(ctx: &mut Ctx) -> Self;
}

/// The next number.
pub struct Int(pub i64);

impl FromCtx for Int {
    fn from_ctx(ctx: &mut Ctx) -> Int {
        let value = ctx.args[ctx.next];
        ctx.next += 1;
        Int(value)
    }
}

/// How many numbers are left: an extractor that only looks.
pub struct Remaining(pub i64);

impl FromCtx for Remaining {
    fn from_ctx(ctx: &mut Ctx) -> Remaining {
        let left = ctx.args.len() - ctx.next;
        Remaining(i64::try_from(left).expect("fewer than i64::MAX numbers"))
    }
}
```

`Int` takes the next number; `Remaining` only looks at how many numbers are left,
without taking any, and hands the count over as an `i64`, the type the handlers
compute with. Next come the tags. As in Chapter 6, they are types that are
never instantiated; their only job is to keep impls apart:

```rust
/// Tag of the base case: nothing left to extract.
pub struct Done;

/// Tag of one step: `A` was extracted, and `M` is the tag of what comes next.
pub struct More<M>(PhantomData<M>);
```

and the trait, with its tag parameter `M`:

```rust
/// A curried handler: something that, given the context, produces a number.
pub trait Curried<M> {
    fn run(self, ctx: &mut Ctx) -> i64;
}
```

Now the two impls. Think of the list again: a handler is either *done* (there is
nothing left to extract, we have the result) or it needs *one more* argument
before it can continue. The first case:

```rust
/// Base case: a plain value is a handler that extracts nothing.
impl<R: Into<i64>> Curried<Done> for R {
    fn run(self, _: &mut Ctx) -> i64 {
        self.into()
    }
}
```

A plain value that converts into `i64` is a handler: running it extracts nothing
and returns the value. The second case is where the recursion lives:

```rust
/// Step: a function of one extractor whose result is again a handler.
impl<F, A, G, M> Curried<More<(A, M)>> for F
where
    F: FnOnce(A) -> G,
    A: FromCtx,
    G: Curried<M>,
{
    fn run(self, ctx: &mut Ctx) -> i64 {
        let a = A::from_ctx(ctx);
        self(a).run(ctx)
    }
}
```

Read the `where` clause slowly. `F: FnOnce(A) -> G` says that `F` is a function
of one argument. `A: FromCtx` says that the argument is an extractor. And
`G: Curried<M>` says that what `F` returns is *again a handler*, with its own tag
`M`. That last bound is recursive: to know whether `F` is a handler, the
compiler must know whether `G` is one, which may require knowing whether the
closure that `G` returns is one, and so on, until it reaches a plain value. The
body mirrors the bound: extract one argument, call `F` with it, and run whatever
comes back.

Why do these two impls not overlap? Their heads are `Curried<Done> for R` and
`Curried<More<(A, M)>> for F`. `Done` and `More<..>` are different types, so no
choice of type parameters makes the two heads the same: by the reasoning of
Chapter 6, coherence is satisfied by the shape of the tags alone, without the
compiler having to prove that a value is never also a function.

Here is a function that runs a handler on a list of numbers:

```rust
fn exec<M, H: Curried<M>>(handler: H, args: &[i64]) -> i64 {
    handler.run(&mut Ctx {
        args: args.to_vec(),
        next: 0,
    })
}
```

and three calls. Before you run them: the first passes the number `41i32` as a
handler. Which impl applies, and what is printed?

```rust
// Arity 0: a bare value.
println!("{}", exec(41i32, &[]));
// Arity 1.
println!("{}", exec(|Int(a)| a * 2, &[21]));
// Arity 3.
println!(
    "{}",
    exec(|Int(a)| move |Int(b)| move |Int(c)| a * b + c, &[6, 7, 0])
);
```

```text
41
42
42
```

`41i32` is not a function, so only the base impl can apply (`i32: Into<i64>`),
and the handler extracts nothing and returns 41. `|Int(a)| a * 2` is a function
of one `Int` that returns an `i64`; the step impl applies once, then the base
impl for the `i64`. The third handler takes three numbers through three nested
closures and computes `6 * 7 + 0`.

### How the compiler finds the tag

It is worth following the compiler through the third call once, because the
same search happens in every curried handler. The goal is
`F: Curried<?M>`, where `F` is the type of the outer closure and `?M` is unknown.

1. Two impls could apply. The base impl needs `F: Into<i64>`; a closure is not a
   number, so it is ruled out. The step impl needs `F: FnOnce(?A) -> ?G`. The
   closure takes an `Int` and returns the middle closure, so `?A = Int` and
   `?G` is the middle closure's type. The remaining sub-goals are
   `Int: FromCtx` (true) and `?G: Curried<?M2>`, and the answer so far is
   `?M = More<(Int, ?M2)>`.
2. The same reasoning for the middle closure gives `?M2 = More<(Int, ?M3)>`, and
   a new goal for the inner closure.
3. Again: `?M3 = More<(Int, ?M4)>`, and a goal for what the inner closure
   returns, which is an `i64`.
4. `i64` is not a function, so the step impl is ruled out; the base impl
   applies because `i64: Into<i64>`, and `?M4 = Done`.

Putting the pieces together, the tag is
`More<(Int, More<(Int, More<(Int, Done)>)>)>`. At every step exactly one impl
could apply, which is what lets the compiler commit to it without any help from
you. Chapter 16 calls this *inference by unique candidate* and looks at what
happens when it fails.

### Why two impls are enough

It may still feel like a trick that two impls handle every arity, when the
library of Chapter 7 needed one impl per arity. The difference is where the
counting happens. A per-arity impl says, in one step, "a function of exactly
three extractors is a handler". The curried impls never mention a number. They
say two things: a value is a handler; and if something is a handler, then a
function of one extractor that returns it is a handler too. From those two
statements, the compiler can conclude that a chain of any length is a handler,
by applying the second one as many times as the chain is long. If that sounds
like a proof by induction, it is one: a base case and a step, and the compiler
does the unrolling for each handler it meets. Chapter 16 shows that every impl
in this book can be read this way, as a rule from which the compiler builds
proofs.

## The tag is the story of the search

We can ask the compiler what it found. The helper below has the same bound as
`exec`, so the compiler infers `M` the same way, and returns the name of `M`
(`code/examples/ch15_curried_tags.rs`):

```rust
/// The tag the compiler inferred for `handler`, without the module path.
/// (`type_name` is meant for diagnostics; its exact format is not guaranteed.)
fn tag_of<M, H: Curried<M>>(_handler: &H) -> String {
    type_name::<M>().replace("ch15_curried_tags::", "")
}
```

Predict the four tags before you look:

```rust
println!("{}", tag_of(&41i32));
println!("{}", tag_of(&|Int(a)| a * 2));
println!("{}", tag_of(&|Int(a)| move |Remaining(r)| a + r));
println!(
    "{}",
    tag_of(&|Int(a)| move |Int(b)| move |Int(c)| a * b + c)
);
```

```text
Done
More<(Int, Done)>
More<(Int, More<(Remaining, Done)>)>
More<(Int, More<(Int, More<(Int, Done)>)>)>
```

Each tag reads like a record of the search: "extracted an `Int`, then a
`Remaining`, then reached a value" is
`More<(Int, More<(Remaining, Done)>)>`. The tag is a list of the extractor types,
built from the same two pieces as the impls: `Done` for the empty list and
`More<(A, M)>` for "one more, followed by the rest". Nothing of it exists at run
time; `Done` and `More` are never constructed. Chapter 16 takes this observation
seriously and reads every tag in the book as the proof the compiler found.

## Nine arguments, and more

The point of all this was to go past a cap, so let us write a handler of nine
arguments. No impl mentions nine anywhere:

```rust
// Arity 9: no macro, no impl for nine arguments.
#[rustfmt::skip]
let sum9 = |Int(a)| move |Int(b)| move |Int(c)| move |Int(d)| move |Int(e)|
           move |Int(f)| move |Int(g)| move |Int(h)| move |Int(i)|
           a + b + c + d + e + f + g + h + i;
println!("{}", exec(sum9, &[1, 2, 3, 4, 5, 6, 7, 8, 9]));
```

```text
45
```

How far can you go? Each argument adds one level of nesting to the closures, to
the tag, and to the chain of obligations the compiler must check
(`F: Curried<..>` requires `G: Curried<..>`, which requires ...). The compiler
does not follow such chains forever: it stops at a depth set by the crate's
*recursion limit*, 128 unless the crate says otherwise. To see what happens at
the limit without writing a hundred closures, the next program lowers the limit
to 16 with a crate attribute and writes thirteen arguments
(`code/compile_fail/ch15_recursion_limit.rs`; the definitions are the same as
before):

```rust
#![recursion_limit = "16"]
```

```rust
pub fn caller() {
    #[rustfmt::skip]
    exec(|Int(a)| move |Int(b)| move |Int(c)| move |Int(d)| move |Int(e)|
         move |Int(f)| move |Int(g)| move |Int(h)| move |Int(i)| move |Int(j)|
         move |Int(k)| move |Int(l)| move |Int(m)|
         a + b + c + d + e + f + g + h + i + j + k + l + m);
}
```

```text
error[E0275]: overflow evaluating the requirement `i64: From<i64>`
  --> compile_fail/ch15_recursion_limit.rs:32:5
   |
32 | /     exec(|Int(a)| move |Int(b)| move |Int(c)| move |Int(d)| move |Int(e)|
33 | |          move |Int(f)| move |Int(g)| move |Int(h)| move |Int(i)| move |Int(j)|
34 | |          move |Int(k)| move |Int(l)| move |Int(m)|
35 | |          a + b + c + d + e + f + g + h + i + j + k + l + m);
   | |___________________________________________________________^
   |
   = help: consider increasing the recursion limit by adding a `#![recursion_limit = "32"]` attribute to your crate (`ch15_recursion_limit`)
   = note: required for `i64` to implement `Into<i64>`
note: required for `i64` to implement `Curried<Done>`
  --> compile_fail/ch15_recursion_limit.rs:23:20
   |
23 | impl<R: Into<i64>> Curried<Done> for R {}
   |         ---------  ^^^^^^^^^^^^^     ^
   |         |
   |         unsatisfied trait bound introduced here
   = note: 13 redundant requirements hidden
   = note: required for `{closure@compile_fail/ch15_recursion_limit.rs:32:10: 32:18}` to implement `Curried<More<(Int, More<(Int, More<(Int, More<(Int, More<_>)>)>)>)>>`
note: required by a bound in `exec`
  --> compile_fail/ch15_recursion_limit.rs:27:15
   |
27 | fn exec<M, H: Curried<M>>(_handler: H) {}
   |               ^^^^^^^^^^ required by this bound in `exec`
   = note: the full name for the type has been written to 'ch15_recursion_limit.long-type.txt'
   = note: consider using `--verbose` to print the full type name to the console
```

The error code is new: E0275, "overflow evaluating the requirement". The
requirement named first, `i64: From<i64>`, is perfectly true; it is merely the
deepest one in the chain, where the compiler ran out of depth. The notes walk
back up: `i64: Into<i64>` is needed for `i64: Curried<Done>`, then "13 redundant
requirements hidden", then the outermost one, whose tag is printed with `More<_>`
where the compiler gave up spelling it out. The help gives the fix: raise the
limit with `#![recursion_limit = "32"]` at the top of the crate. The last two
notes say that the full type was too long to print and was written to a file
(the book shows a fixed file name; yours will have a hash in it).

With rustc 1.101.0, the largest curried handler that compiles is four arguments
below the limit: twelve with a limit of 16, and 124 with the default of 128.
The program `code/examples/ch15_many_arguments.rs` builds a handler of 124
arguments with a small macro (closures nest when you write them one after the
other, so a flat repetition is enough):

```rust
/// `curried_sum!(a b c)` writes
/// `move |Int(a)| move |Int(b)| move |Int(c)| 0 + a + b + c`:
/// closures nest by juxtaposition, so a flat repetition is enough.
macro_rules! curried_sum {
    ($($arg:ident)*) => { $(move |Int($arg)|)* 0 $(+ $arg)* };
}
```

It compiles and prints the sum:

```text
sum of 1..=124 = 7750
```

and the same program with 125 arguments, `code/compile_fail/ch15_too_many_curried.rs`,
fails with E0275 and suggests `#![recursion_limit = "256"]`. So the curried
construction does not remove the limit; it replaces a limit in the *library*
(how many impls the macro wrote) with a limit in the *compiler* (how deep it may
search), which each crate can raise for itself.

### Extractors that see each other

Because the extractors run one after another on the same `&mut Ctx`, a later
extractor can see what an earlier one did. `Remaining` reports how many numbers
are left after the extractors before it took theirs:

```rust
// An extractor that observes how far the others have got.
let progress = |Int(first)| move |Remaining(left)| first * 100 + left;
println!("{}", exec(progress, &[7, 1, 1, 1]));
```

```text
703
```

The first `Int` took the 7, so three numbers remain: 7 × 100 + 3. The order of
the arguments is the order of the effects, exactly as in axum. Chapter 17 is
about what that order means and when a framework should avoid it.

### Erasing curried handlers

A framework also needs to store handlers of different types side by side, as
the routers of Chapters 7 and 8 do. Nothing changes for curried handlers: as
soon as the compiler has found the tag, a closure can call the handler and
forget both its type and its tag.

```rust
/// Erase a curried handler: after this, no type mentions `M` or `H`. The box is
/// `'static` because what the closure captures, `handler`, is.
fn register<M, H>(handler: H) -> Box<dyn Fn(&mut Ctx) -> i64>
where
    H: Curried<M> + Clone + 'static,
{
    Box::new(move |ctx| handler.clone().run(ctx))
}
```

```rust
let registry = [
    ("answer", register(42i64)),
    ("double", register(|Int(a)| a * 2)),
    (
        "mul_add",
        register(|Int(a)| move |Int(b)| move |Int(c)| a * b + c),
    ),
];
for (name, handler) in &registry {
    let mut ctx = Ctx {
        args: vec![3, 4, 5],
        next: 0,
    };
    println!("{name:<8} -> {}", handler(&mut ctx));
}
```

```text
answer   -> 42
double   -> 6
mul_add  -> 17
```

Each handler is called with a fresh context holding 3, 4 and 5. The constant
ignores it, `double` takes the 3, and `mul_add` takes all three numbers:
3 × 4 + 5. The bound `H: Clone` is there for the same reason as in Chapter 7:
running a handler consumes it (`run` takes `self`), and the boxed closure must be
callable many times, so it runs a clone. A closure that captures nothing, as all
of these do, is `Copy`, and so `Clone` too.

## What currying costs

Curried handlers lift the cap with two impls and no macro. They are also clearly
less pleasant to use than the per-arity impls of Chapter 7, in several ways.

The call syntax is the obvious one: `|a| move |b| move |c| ..` instead of
`|a, b, c|`, and named functions do not curry themselves (a `fn` of three
arguments is not a function of one argument returning a function).

The diagnostics are the less obvious one. Here is a curried handler whose second
step takes a `String`, which is not an extractor
(`code/compile_fail/ch15_curried_not_an_extractor.rs`):

```rust
pub fn caller() {
    exec(|Int(a)| move |s: String| a + s.len() as i64);
}
```

```text
error[E0277]: the trait bound `{closure@compile_fail/ch15_curried_not_an_extractor.rs:28:10: 28:18}: Curried<_>` is not satisfied
  --> compile_fail/ch15_curried_not_an_extractor.rs:28:10
   |
28 |     exec(|Int(a)| move |s: String| a + s.len() as i64);
   |     ---- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `Curried<_>` is not implemented for closure `{closure@compile_fail/ch15_curried_not_an_extractor.rs:28:10: 28:18}`
  --> compile_fail/ch15_curried_not_an_extractor.rs:28:10
   |
28 |     exec(|Int(a)| move |s: String| a + s.len() as i64);
   |          ^^^^^^^^
note: required by a bound in `exec`
  --> compile_fail/ch15_curried_not_an_extractor.rs:24:15
   |
24 | fn exec<M, H: Curried<M>>(_handler: H) {}
   |               ^^^^^^^^^^ required by this bound in `exec`
```

The message talks only about the *outer* closure: it does not implement
`Curried<_>`. It does not mention `String`, the inner closure, or `FromCtx`.
The reason is the search we followed earlier. For the outer closure, the base
impl fails (it is not a number) and the step impl fails *somewhere inside* (its
sub-goal for the inner closure has no solution). The compiler reports the goal
that failed at the top, and the reason is buried several levels down. With
per-arity impls the same mistake also produces a top-level error, but at least
there is only one level to look at, and a note from `on_unimplemented` can say
what every argument must be. Chapter 18 collects techniques for getting better
messages out of the pattern.

| | Per-arity impls (Chapter 7) | Curried handlers |
|---|---|---|
| arities | 0 to N, one impl each | any, with two impls |
| limit | the library's N | the crate's recursion limit (limit − 4) |
| call syntax | `\|a, b, c\| ..` | `\|a\| move \|b\| move \|c\| ..` |
| named functions | work as they are | must be written curried |
| errors | one level, can carry a note | reported at the top of a deep search |
| tag | a tuple of argument types | a nested chain of steps |

## Heterogeneous lists

Currying put the recursion in the function. The second technique puts it in the
values. To see why you would want that, consider a different style of framework.
In warp, you do not write a handler with many arguments; you build a *filter*
by combining small filters, and each small filter may extract some values from
the request:

```rust
// warp style (not compiled): each filter extracts zero or one values.
path("users").and(param::<u32>()).and(path("posts")).and(param::<String>())
```

`path("users")` extracts nothing, `param::<u32>()` extracts a `u32`, and so on.
The combined filter should extract `(u32, String)`: everything the parts
extracted, in order. So `and` must *concatenate* what its two sides extract.
With tuples, concatenation is hopeless: `(u32,)` and `(String,)` give
`(u32, String)`, but `(u32, u8)` and `(String,)` give `(u32, u8, String)`, and
you would need one impl for every pair of lengths. For lengths up to 16 that is
17 × 17 = 289 impls.

The way out is the linked-list idea again, this time for values whose types
differ. A *heterogeneous list* (an *HList*) is either the empty list or a pair
of a head and a tail list, where the head can have any type
(`code/examples/ch15_hlist.rs`):

```rust
/// The empty list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HNil;

/// A head element of type `H` in front of a tail list of type `T`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HCons<H, T>(pub H, pub T);
```

A list of an `i32`, a `&str` and an `f64` is the value
`HCons(1, HCons("two", HCons(3.0, HNil)))`, whose type is
`HCons<i32, HCons<&str, HCons<f64, HNil>>>`. Every element keeps its own type,
unlike a `Vec`, and the length is part of the type, as in a tuple. Two small
macros save the typing:

```rust
/// `hlist![a, b, c]` is `HCons(a, HCons(b, HCons(c, HNil)))`.
macro_rules! hlist {
    () => { HNil };
    ($head:expr $(, $rest:expr)* $(,)?) => { HCons($head, hlist!($($rest),*)) };
}

/// `HList![A, B, C]` is the type `HCons<A, HCons<B, HCons<C, HNil>>>`.
macro_rules! HList {
    () => { HNil };
    ($head:ty $(, $rest:ty)* $(,)?) => { HCons<$head, HList!($($rest),*)> };
}
```

Because a list is built from just two types, a trait needs just two impls to
work on lists of every length. Here the length is computed from the type alone,
as an associated constant:

```rust
/// The length of a list, computed from its type alone.
pub trait Len {
    const LEN: usize;
}

impl Len for HNil {
    const LEN: usize = 0;
}

impl<H, T: Len> Len for HCons<H, T> {
    const LEN: usize = 1 + T::LEN;
}
```

and here each element is described, whatever its type, as long as it implements
`Debug`:

```rust
/// Describe every element, whatever its type, as long as it is `Debug`.
pub trait DescribeAll {
    fn describe_all(&self, out: &mut Vec<String>);
}

impl DescribeAll for HNil {
    fn describe_all(&self, _: &mut Vec<String>) {}
}

impl<H: std::fmt::Debug, T: DescribeAll> DescribeAll for HCons<H, T> {
    fn describe_all(&self, out: &mut Vec<String>) {
        out.push(format!("{:?}: {}", self.0, std::any::type_name::<H>()));
        self.1.describe_all(out);
    }
}
```

The pattern should look familiar: an impl for the empty case, and an impl for
"one element, followed by something that already has the trait". It is the same
pattern as the curried handlers, with `HNil` in place of `Done` and
`HCons<H, T>` in place of `More<(A, M)>`. Here they are at work:

```rust
let list: HList![i32, &str, f64] = hlist![1, "two", 3.0];
println!("{list:?}");
println!("length: {}", <HList![i32, &str, f64] as Len>::LEN);

// The head and the tail are just the two fields of the outer pair.
let HCons(head, tail) = list;
println!("head: {head}, tail: {tail:?}");

let mut lines = Vec::new();
list.describe_all(&mut lines);
for line in lines {
    println!("  {line}");
}
```

```text
HCons(1, HCons("two", HCons(3.0, HNil)))
length: 3
head: 1, tail: HCons("two", HCons(3.0, HNil))
  1: i32
  "two": &str
  3.0: f64
```

The length 3 was computed by the compiler (`1 + 1 + 1 + 0`), and taking the
list apart is ordinary pattern matching on a pair. Heterogeneous lists are
older than Rust; they were popularized in Haskell, where they were studied in
the paper "Strongly typed heterogeneous collections" by Oleg Kiselyov, Ralf
Lämmel and Keean Schupke (Haskell Workshop, 2004).

## Appending lists of any length

Now the operation that tuples could not do. Appending a list `Rhs` to the end of
a list is defined by the two cases of the left list
(`code/examples/ch15_append.rs`):

```rust
/// Put `Rhs` at the end of `Self`.
pub trait Append<Rhs> {
    type Output;
    fn append(self, rhs: Rhs) -> Self::Output;
}

/// The empty list followed by `Rhs` is `Rhs`.
impl<Rhs> Append<Rhs> for HNil {
    type Output = Rhs;
    fn append(self, rhs: Rhs) -> Rhs {
        rhs
    }
}

/// `HCons(h, t)` followed by `Rhs` is `HCons(h, t followed by Rhs)`.
impl<H, T: Append<Rhs>, Rhs> Append<Rhs> for HCons<H, T> {
    type Output = HCons<H, T::Output>;
    fn append(self, rhs: Rhs) -> Self::Output {
        HCons(self.0, self.1.append(rhs))
    }
}
```

Appending to the empty list gives back `Rhs`. Appending to `HCons(h, t)` keeps
`h` in front and appends to the tail. The associated type `Output` computes the
type of the result by the same recursion, so the compiler knows the exact type
of every appended list. Before you run it: what is the type of `both` below?

```rust
let left = hlist![1, "two"];
let right = hlist![3.0, 'x'];
let both = left.append(right);
println!("{both:?}");
println!("{}", short(&both));

let empty_first = HNil.append(hlist![true]);
println!("{empty_first:?}");

let joined = combine((1, "two"), (3.0, 'x'));
println!("{joined:?}");
let with_unit = combine((), ("only",));
println!("{with_unit:?}");
```

```text
HCons(1, HCons("two", HCons(3.0, HCons('x', HNil))))
HCons<i32, HCons<&str, HCons<f64, HCons<char, HNil>>>>
HCons(true, HNil)
(1, "two", 3.0, 'x')
("only",)
```

The second line answers the question: a four-element list whose element types
are those of the two halves, in order. Two impls, every pair of lengths.

warp does exactly this. In warp 0.4.4, `src/generic.rs` defines its HList with a
struct `Product<H, T>` for the pair and `()` for the empty list, and a trait
`Combine` with these two impls (quoted verbatim):

```rust
impl<T: HList> Combine<T> for () {
    type Output = T;
    #[inline]
    fn combine(self, other: T) -> Self::Output {
        other
    }
}

impl<H, T: HList, U: HList> Combine<U> for Product<H, T>
where
    T: Combine<U>,
    Product<H, <T as Combine<U>>::Output>: HList,
{
    type Output = Product<H, <T as Combine<U>>::Output>;

    #[inline]
    fn combine(self, other: U) -> Self::Output {
        Product(self.0, self.1.combine(other))
    }
}
```

Apart from the names and an extra bound that keeps the result inside warp's
`HList` trait, it is our `Append`.

## The cap comes back at the edges

Users do not want to see `HCons(7, HCons("hello", HNil))`; they want tuples, and
functions that take ordinary arguments. So the lists must be converted, at the
edges, to and from tuples. Those conversions are one impl per arity again,
generated here with `all_tuples!` from Chapter 13:

```rust
/// Tuples to lists.
pub trait IntoHList {
    type HList;
    fn into_hlist(self) -> Self::HList;
}

/// Lists to tuples.
pub trait IntoTuple {
    type Tuple;
    fn into_tuple(self) -> Self::Tuple;
}

/// One pair of conversions per arity: tuples are where the cap comes back.
macro_rules! tuple_conversions {
    ($($T:ident),*) => {
        #[allow(non_snake_case, clippy::unused_unit)]
        impl<$($T),*> IntoHList for ($($T,)*) {
            type HList = HList![$($T),*];
            fn into_hlist(self) -> Self::HList {
                let ($($T,)*) = self;
                hlist![$($T),*]
            }
        }

        #[allow(non_snake_case, clippy::unused_unit)]
        impl<$($T),*> IntoTuple for HList![$($T),*] {
            type Tuple = ($($T,)*);
            fn into_tuple(self) -> Self::Tuple {
                let hlist_pat![$($T),*] = self;
                ($($T,)*)
            }
        }
    };
}
all_tuples!(tuple_conversions, 0, 6, T);
```

With them, joining two tuples is: convert both to lists, append, convert back.

```rust
/// Join two tuples: tuple → list, append, list → tuple.
pub fn combine<A, B>(
    a: A,
    b: B,
) -> <<A::HList as Append<B::HList>>::Output as IntoTuple>::Tuple
where
    A: IntoHList,
    B: IntoHList,
    A::HList: Append<B::HList>,
    <A::HList as Append<B::HList>>::Output: IntoTuple,
{
    a.into_hlist().append(b.into_hlist()).into_tuple()
}
```

The output above shows `combine((1, "two"), (3.0, 'x'))` producing
`(1, "two", 3.0, 'x')`. warp has the same function: its `Tuple` trait has a
`combine` method whose body is `self.hlist().combine(other.hlist()).flatten()`,
and its tuple conversions are generated by a macro, `generics!`, for tuples of 1
to 16 elements.

So where did the cap go? Into the conversions. Appending works for lists of any
length, but converting the result back into a tuple works only for the lengths
the macro covered. Joining a four-tuple and a three-tuple with our conversions,
which stop at six (`code/compile_fail/ch15_combine_past_the_cap.rs`):

```rust
type Combined<A, B> =
    <<<A as IntoHList>::HList as Append<<B as IntoHList>::HList>>::Output as IntoTuple>::Tuple;

pub fn caller(_seven: Combined<(u8, u8, u8, u8), (u8, u8, u8)>) {}
```

```text
error[E0277]: the trait bound `HCons<u8, HCons<u8, HCons<u8, HCons<u8, HCons<u8, HCons<u8, HCons<u8, HNil>>>>>>>: IntoTuple` is not satisfied
  --> compile_fail/ch15_combine_past_the_cap.rs:41:23
   |
41 | pub fn caller(_seven: Combined<(u8, u8, u8, u8), (u8, u8, u8)>) {}
   |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `IntoTuple` is not implemented for `HCons<u8, HCons<u8, HCons<u8, HCons<u8, HCons<u8, HCons<u8, HCons<u8, HNil>>>>>>>`
  --> compile_fail/ch15_combine_past_the_cap.rs:7:1
   |
 7 | pub struct HCons<H, T>(H, T);
   | ^^^^^^^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `IntoTuple`:
             HCons<T0, HCons<T1, HCons<T2, HCons<T3, HCons<T4, HCons<T5, HNil>>>>>>
             HCons<T0, HCons<T1, HCons<T2, HCons<T3, HCons<T4, HNil>>>>>
             HCons<T0, HCons<T1, HCons<T2, HCons<T3, HNil>>>>
             HCons<T0, HCons<T1, HCons<T2, HNil>>>
             HCons<T0, HCons<T1, HNil>>
             HCons<T0, HNil>
```

This is one of the clearest diagnostics in the chapter. The seven-element list
was built without trouble; the failure is `IntoTuple` for it. The first help
points at the definition of `HCons`, the type that lacks the impl, and the
second lists the impls that exist, for lengths one to six (the impl for the
empty list, `HNil`, is not shown). The middle of the computation is unbounded;
the edges, where lists meet tuples and function signatures, are not.

The crate frunk offers these lists ready-made, and adds a way to find an element by
its type. Chapter 20 builds a dependency injection container with it.

## A mini-warp

Let us put the pieces together into a small filter library in the style of
warp (`code/examples/ch15_mini_warp.rs`). The context is a route: the path
segments that have not been matched yet, and the query string.

```rust
/// What filters look at: the path segments not matched yet, and the query.
pub struct Route {
    segments: Vec<String>,
    next: usize,
    query: Vec<(String, String)>,
}

impl Route {
    pub fn new(uri: &str) -> Route {
        let (path, query) = uri.split_once('?').unwrap_or((uri, ""));
        let segments = path.split('/').filter(|s| !s.is_empty()).map(String::from);
        let query = query.split('&').filter_map(|pair| pair.split_once('='));
        Route {
            segments: segments.collect(),
            next: 0,
            query: query.map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        }
    }

    fn next_segment(&mut self) -> Option<String> {
        let segment = self.segments.get(self.next)?.clone();
        self.next += 1;
        Some(segment)
    }
}
```

A filter either rejects the route (`None`) or extracts a heterogeneous list of
values. It has two combinators, `and` and `map`, whose bounds carry all the
type-level work:

```rust
/// A filter either rejects the route (`None`) or extracts a list of values.
pub trait Filter: Sized {
    type Extract;

    fn filter(&self, route: &mut Route) -> Option<Self::Extract>;

    /// Run `self`, then `other`; extract both lists, appended.
    fn and<F: Filter>(self, other: F) -> And<Self, F>
    where
        Self::Extract: Append<F::Extract>,
    {
        And {
            first: self,
            second: other,
        }
    }

    /// Call `fun` with the extracted values as its arguments.
    fn map<Fun: Func<Self::Extract>>(self, fun: Fun) -> Map<Self, Fun> {
        Map { filter: self, fun }
    }
}
```

`and` requires that what `self` extracts can have what `other` extracts appended
to it. `map` requires that `fun` can be called with the extracted values, a
trait we write below. The basic filters extract nothing, or one value:

```rust
/// Match one literal segment; extract nothing.
pub struct Path(&'static str);

pub fn path(segment: &'static str) -> Path {
    Path(segment)
}

impl Filter for Path {
    type Extract = HNil;
    fn filter(&self, route: &mut Route) -> Option<HNil> {
        (route.next_segment()? == self.0).then_some(HNil)
    }
}

/// Parse one segment as a `T`; extract it.
pub struct Param<T>(std::marker::PhantomData<fn() -> T>);

pub fn param<T: FromStr>() -> Param<T> {
    Param(std::marker::PhantomData)
}

impl<T: FromStr> Filter for Param<T> {
    type Extract = HList![T];
    fn filter(&self, route: &mut Route) -> Option<HList![T]> {
        Some(hlist![route.next_segment()?.parse().ok()?])
    }
}

/// Parse the query value `key` as a `T`; extract it.
pub struct Query<T>(&'static str, std::marker::PhantomData<fn() -> T>);

pub fn query<T: FromStr>(key: &'static str) -> Query<T> {
    Query(key, std::marker::PhantomData)
}

impl<T: FromStr> Filter for Query<T> {
    type Extract = HList![T];
    fn filter(&self, route: &mut Route) -> Option<HList![T]> {
        let (_, value) = route.query.iter().find(|(k, _)| k == self.0)?;
        Some(hlist![value.parse().ok()?])
    }
}

/// Succeed only if every segment has been matched.
pub struct End;

pub fn end() -> End {
    End
}

impl Filter for End {
    type Extract = HNil;
    fn filter(&self, route: &mut Route) -> Option<HNil> {
        (route.next == route.segments.len()).then_some(HNil)
    }
}
```

`And` runs its first filter, then its second, and appends the results; its
`Extract` type is computed by `Append`:

```rust
pub struct And<A, B> {
    first: A,
    second: B,
}

impl<A: Filter, B: Filter> Filter for And<A, B>
where
    A::Extract: Append<B::Extract>,
{
    type Extract = <A::Extract as Append<B::Extract>>::Output;

    fn filter(&self, route: &mut Route) -> Option<Self::Extract> {
        let first = self.first.filter(route)?;
        let second = self.second.filter(route)?;
        Some(first.append(second))
    }
}
```

(warp's `And` also runs the first filter to completion and only then the second:
its future, in `src/filter/and.rs`, moves from a state `First` to a state
`Second`.)

The last piece calls a function with the elements of a list as its arguments.
This is the tuple-dispatch pattern of Chapter 7 once more, with the list as the
tag: one impl per arity, saying that a function of n arguments can be called
with a list of n values:

```rust
/// A function that can be called with the values of the list `Args` spread out
/// as arguments. This is the tuple-dispatch pattern again, with a list as the tag.
pub trait Func<Args> {
    type Output;
    fn call(&self, args: Args) -> Self::Output;
}

macro_rules! impl_func {
    ($($T:ident),*) => {
        #[allow(non_snake_case)]
        impl<Fun, R, $($T),*> Func<HList![$($T),*]> for Fun
        where
            Fun: Fn($($T),*) -> R,
        {
            type Output = R;
            fn call(&self, args: HList![$($T),*]) -> R {
                let hlist_pat![$($T),*] = args;
                self($($T),*)
            }
        }
    };
}
all_tuples!(impl_func, 0, 6, T);
```

warp's `Func<Args>` trait in `src/generic.rs` has the same shape and is
generated by the same `generics!` macro as its tuple conversions, for one to
sixteen arguments, both for its `Product` lists and for tuples. `Map` calls the
function and extracts its result:

```rust
pub struct Map<F, Fun> {
    filter: F,
    fun: Fun,
}

impl<F: Filter, Fun: Func<F::Extract>> Filter for Map<F, Fun> {
    type Extract = HList![Fun::Output];

    fn filter(&self, route: &mut Route) -> Option<Self::Extract> {
        let args = self.filter.filter(route)?;
        Some(hlist![self.fun.call(args)])
    }
}
```

To serve requests, finished routes are erased into boxed closures, as in every
router of this book:

```rust
/// Erase a finished route: anything that extracts exactly one `String`.
type Endpoint = Box<dyn Fn(&mut Route) -> Option<String>>;

fn endpoint<F: Filter<Extract = HList![String]> + 'static>(f: F) -> Endpoint {
    Box::new(move |route| f.filter(route).map(|HCons(reply, HNil)| reply))
}

fn serve(endpoints: &[Endpoint], uri: &str) -> String {
    endpoints
        .iter()
        .find_map(|endpoint| endpoint(&mut Route::new(uri)))
        .unwrap_or_else(|| "404 not found".to_string())
}
```

And here is a small application. Predict the second line of the output: what
type does the combined filter extract?

```rust
let post_of_user = path("users")
    .and(param::<u32>())
    .and(path("posts"))
    .and(param::<String>())
    .and(end());

// What `post_of_user` extracts: the two `path` filters contributed nothing.
let mut route = Route::new("/users/7/posts/hello");
let extracted = post_of_user.filter(&mut route).unwrap();
println!("{extracted:?}");
println!("{}", short(&extracted));

let endpoints = vec![
    endpoint(
        post_of_user
            .map(|id: u32, slug: String| format!("post {slug} of user {id}")),
    ),
    endpoint(
        path("search")
            .and(query::<String>("q"))
            .and(query::<u32>("page"))
            .and(end())
            .map(|q: String, page: u32| format!("search {q:?}, page {page}")),
    ),
    endpoint(path("ping").and(end()).map(|| "pong".to_string())),
];

for uri in [
    "/users/7/posts/hello",
    "/users/x/posts/hello",
    "/search?q=rust&page=2",
    "/search?q=rust",
    "/ping",
] {
    println!("{uri:<22} -> {}", serve(&endpoints, uri));
}
```

```text
HCons(7, HCons("hello", HNil))
HCons<u32, HCons<alloc::string::String, HNil>>
/users/7/posts/hello   -> post hello of user 7
/users/x/posts/hello   -> 404 not found
/search?q=rust&page=2  -> search "rust", page 2
/search?q=rust         -> 404 not found
/ping                  -> pong
```

Five filters were combined, but the extracted list has two elements: the two
`path` filters and `end()` extracted `HNil`, and appending `HNil` changes
nothing. The closure `|id: u32, slug: String|` is accepted by `map` because
`Func<HList![u32, String]>` is implemented for two-argument functions. A route
whose parameter does not parse (`x` is not a `u32`) is rejected by its filter,
and the next route is tried; the search route needs both query values.

Compare the bounds with warp's own. In warp 0.4.4, `Filter::and` is declared
with these bounds (a last one, on the rejection types, is left out):

```rust
    fn and<F>(self, other: F) -> And<Self, F>
    where
        Self: Sized,
        <Self::Extract as Tuple>::HList: Combine<<F::Extract as Tuple>::HList>,
        F: Filter + Clone,
```

and `Filter::map` with `F: Func<Self::Extract> + Clone`. warp's `Extract` is a
tuple that is converted to an HList to be combined; ours is an HList throughout.
Either way the cap appears where it must: warp's `Extract` types are tuples of at
most sixteen elements, and `map` accepts functions of at most sixteen arguments.

## Common confusions

- **"Currying makes Rust variadic."** It does not. Each closure still takes
  exactly one argument. What handles any number of them is the *trait*, through
  a recursive bound; the language did not change.
- **"The tag is stored in the handler."** `Done` and `More` are never
  constructed. The tag exists only while the compiler checks the program; the
  compiled code is the same as if you had called the closures by hand.
- **"Heterogeneous lists remove the cap."** They remove it in the middle: append,
  length, and anything else defined by the two cases. Wherever a list must
  become a tuple, or the arguments of a function, an impl per arity is needed
  again.
- **"An HList is a `Vec` of values of different types."** A `Vec` has one
  element type and a length known at run time; an HList has a type per element
  and a length known at compile time. It is closer to a tuple built from pairs.
- **"E0275 means my program is wrong."** It means the compiler stopped searching
  at the recursion limit. If the requirement is true (as `i64: From<i64>` is),
  raising the limit with `#![recursion_limit = ".."]` is the fix.
- **"`move` is optional in curried closures."** Without it each inner closure
  borrows the arguments of the closures around it, which are gone by the time
  it runs (E0373).

## Summary

- A tuple-dispatch library writes one impl per arity, so it has a cap: a handler
  with more arguments matches no impl.
- Giving the arguments a recursive structure lets two impls cover every length:
  one for "done", one for "one more, then the rest".
- Curried handlers (`|a| move |b| ..`) put the recursion in the function. The
  bound `F: FnOnce(A) -> G, G: Curried<M>` is recursive; the tags `Done` and
  `More<(A, M)>` keep the two impls apart.
- The inferred tag spells out the search: one `More` per extracted argument, in
  order, ending in `Done`.
- The limit moves from the library to the compiler: with rustc 1.101.0 a curried
  handler may have up to four arguments fewer than the recursion limit (124 by
  default); `#![recursion_limit]` raises it. Diagnostics report failures at the
  top of the search.
- Heterogeneous lists (`HCons`/`HNil`) put the recursion in the values. One
  recursive `Append` concatenates lists of any lengths; warp's `Combine` is the
  same trait.
- Where lists meet tuples or function signatures (`IntoTuple`, `Func`), the cap
  returns: warp's tuples and `Func` stop at sixteen.

## Exercises

1. Make the curried extractors fallible: change `FromCtx::from_ctx` to return
   `Result<Self, String>` and `Curried::run` to return `Result<i64, String>`, and
   write an extractor `Positive` that rejects numbers that are not positive. What
   happens to the closures after a failed step?

   *Hint:* only the step impl changes in an interesting way; the `?` operator
   does the rest.

2. Predict the tag of `|Remaining(r)| move |Int(a)| move |Int(b)| a + b + r`,
   then check your answer with `tag_of`.

   *Hint:* one `More` per argument, in the order of the arguments, and the base
   case at the end.

3. Write a trait that reverses a heterogeneous list, at the type level and at run
   time: `reverse(hlist![1, "two", 3.0])` should be `hlist![3.0, "two", 1]`.

   *Hint:* reversing is easiest with an accumulator: a helper trait
   `ReverseOnto<Acc>` that moves the elements of `Self` one by one onto the front
   of `Acc`.

4. Add a filter `rest()` to the mini-warp that extracts all the segments that
   have not been matched yet as one `Vec<String>`, and use it for a route
   `/files/...` that returns the rest of the path.

   *Hint:* it extracts a one-element list, and it must mark the segments as
   matched so that `end()` succeeds after it.

5. In warp, `and` concatenates lists of any length. Why, then, can a warp filter
   not extract seventeen values?

   *Hint:* look at the bound on `FilterBase::Extract` and at the macro that
   generates warp's tuple conversions.
