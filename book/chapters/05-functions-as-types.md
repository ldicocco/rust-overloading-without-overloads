# Chapter 5 · Functions as Types: Fn Traits, Closures and Tuples

A web framework that accepts "any function whose arguments it can supply" has
to do something that sounds impossible in a statically typed language: look at
a function it has never seen, find out what arguments the function wants, and
produce them. In a dynamic language you would inspect the function at run time.
Rust has no such inspection, and still axum's `get(handler)` knows that
`async fn show(Path(id): Path<u32>, State(db): State<Db>)` wants a path
parameter and the state.

The answer is that the compiler does the inspection, at compile time, through
the type system. Functions in Rust are values, every function value has a type,
and those types implement traits whose parameters *are* the function's argument
types. A generic bound such as `F: Fn(A, B) -> R` is a question the compiler can
answer for any function you give it: "what are `A`, `B` and `R` for this one?"

This chapter is about that question. It starts from what a function value is,
looks at the three traits that every callable implements, shows that their
arguments form a single tuple, and then demonstrates the one fact the rest of
the book is built on: inference can read the parameter types off any function.
It ends with the problem that fact creates, which Chapters 6 and 7 solve.

**In this chapter you will learn:**
- that every function item and every closure has its own unique, usually
  zero-sized, type, and how function pointers differ from them
- what `FnOnce`, `FnMut` and `Fn` promise, and how a closure's captures decide
  which of them it implements
- that `Fn(A, B) -> R` is shorthand for a trait whose parameter is the tuple
  `(A, B)`
- how a generic bound lets inference recover a function's parameter and return
  types, and why that needs one bound per number of arguments
- where a closure's parameter types come from, and when you must write them
- how captures decide whether a closure is `Clone`, `Copy`, `Send` and
  `'static`
- how `Box<dyn Fn>` stores different functions with the same signature, and
  why functions with different signatures cannot share one collection

## Every function has its own type

Start with a question that sounds too simple: what is the type of `double` in
`let f = double;`? `code/examples/ch05_unique_types.rs` defines two ordinary
functions with the same signature:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

fn triple(x: i32) -> i32 {
    x * 3
}
```

and then makes five values: the two functions, two closures with identical
bodies, and a closure that captures a variable:

```rust
let f = double;
let g = triple;
let c1 = |x: i32| x * 2;
let c2 = |x: i32| x * 2;
let factor = 5_i64;
let c3 = move |x: i32| i64::from(x) * factor;
```

For each value it prints its size and its type's name (with
`std::any::type_name_of_val`), and then it compares the types themselves, using
their `TypeId`:

```rust
for (name, type_name, size) in [
    ("f", type_name_of_val(&f), size_of_val(&f)),
    ("g", type_name_of_val(&g), size_of_val(&g)),
    ("c1", type_name_of_val(&c1), size_of_val(&c1)),
    ("c2", type_name_of_val(&c2), size_of_val(&c2)),
    ("c3", type_name_of_val(&c3), size_of_val(&c3)),
] {
    println!("{name:<3} {size} bytes  {type_name}");
}
println!(
    "f and g have the same type:   {}",
    type_id_of(&f) == type_id_of(&g)
);
println!(
    "c1 and c2 have the same type: {}",
    type_id_of(&c1) == type_id_of(&c2)
);
```

Before you run it: how big is `f`? Are `f` and `g` of the same type? And `c1`
and `c2`, whose source text is identical?

```text
f   0 bytes  ch05_unique_types::double
g   0 bytes  ch05_unique_types::triple
c1  0 bytes  ch05_unique_types::main::{{closure}}
c2  0 bytes  ch05_unique_types::main::{{closure}}
c3  8 bytes  ch05_unique_types::main::{{closure}}
f and g have the same type:   false
c1 and c2 have the same type: false
```

Four of the five values occupy zero bytes. A function item such as `double` is
a value of a type that has exactly one value, and that type is named after the
function: the compiler calls it `fn(i32) -> i32 {double}` in diagnostics. Since
there is only one possible value, there is nothing to store: the type itself
says which function to call. The same holds for a closure that captures
nothing. Only `c3`, which captured an `i64`, needs storage, and it needs
exactly the eight bytes of what it captured. A closure is laid out like a
struct whose fields are its captures.

The last two lines are the important ones. `f` and `g` have different types,
although their signatures are identical. So do `c1` and `c2`, although even
their bodies are identical: every closure expression in the source creates a
new, anonymous type. The two closures have the same printed name only because
`type_name` cannot spell anonymous types any better; `TypeId` sees through that.
(`type_name` is meant for diagnostics; its exact output is not guaranteed and
may change between compiler versions.)

Since `f` and `g` have different types, one variable cannot hold first one and
then the other (`code/compile_fail/ch05_two_fn_items.rs`):

```rust
pub fn caller() -> i32 {
    let mut op = double;
    op = triple;
    op(7)
}
```

```text
error[E0308]: mismatched types
  --> compile_fail/ch05_two_fn_items.rs:14:10
   |
13 |     let mut op = double;
   |                  ------ expected due to this value
14 |     op = triple;
   |          ^^^^^^ expected fn item, found a different fn item
   |
   = note: expected fn item `fn(_) -> _ {double}`
              found fn item `fn(_) -> _ {triple}`
   = note: different fn items have unique types, even if their signatures are the same
   = help: consider casting both fn items to fn pointers using `as fn(i32) -> i32`
```

The labels tell the story in order. "expected due to this value" points at
`double`: the type of `op` was fixed by its initializer. The main label, "expected
fn item, found a different fn item", points at `triple`. The first note spells
the two types, `fn(_) -> _ {double}` and `fn(_) -> _ {triple}` (the
`{double}` part is the name that makes the type unique), and the second note
states the rule in one sentence: "different fn items have unique types, even if
their signatures are the same". The `help` points at the way out.

### Function pointers

That way out is a *function pointer* type, written `fn(i32) -> i32`. A value of
this type is an address of a function with that signature; every function with
that signature can be stored in it. Function items coerce to function pointers,
and so do closures that capture nothing, because such a closure is, underneath,
just a function (`code/examples/ch05_fn_pointers.rs`):

```rust
// Four different types, one function-pointer type: the array needs one.
let ops: [fn(i32) -> i32; 4] = [double, triple, |x| x + 1, identity::<i32>];
let results: Vec<i32> = ops.iter().map(|op| op(10)).collect();
println!("{results:?}");
```

An array has one element type, so the four elements, of four different types
(two function items, a closure, and an instance of a generic function), must
all coerce to it. Writing the pointer type for the variable fixes the problem
of the previous program:

```rust
// With the pointer type written down, one variable can hold either function.
let mut op: fn(i32) -> i32 = double;
println!("double: {}", op(7));
op = triple;
println!("triple: {}", op(7));
```

```rust
println!(
    "size of fn(i32) -> i32: {} bytes",
    size_of::<fn(i32) -> i32>()
);
```

```text
[20, 30, 11, 10]
double: 14
triple: 21
size of fn(i32) -> i32: 8 bytes
```

Unlike a function item, a function pointer takes space: eight bytes on this
64-bit machine. The information that was in the type is now in the value, and
calling through it is an indirect call. You have traded a type per function for
one type for all of them.

A closure that captures something cannot make that trade
(`code/compile_fail/ch05_capturing_to_fn_pointer.rs`):

```rust
pub fn caller() -> i32 {
    let factor = 3;
    let scale: fn(i32) -> i32 = |x| x * factor;
    scale(7)
}
```

```text
error[E0308]: mismatched types
 --> compile_fail/ch05_capturing_to_fn_pointer.rs:6:33
  |
6 |     let scale: fn(i32) -> i32 = |x| x * factor;
  |                --------------   ^^^^^^^^^^^^^^ expected fn pointer, found closure
  |                |
  |                expected due to this
  |
  = note: expected fn pointer `fn(i32) -> i32`
                found closure `{closure@compile_fail/ch05_capturing_to_fn_pointer.rs:6:33: 6:36}`
note: closures can only be coerced to `fn` types if they do not capture any variables
 --> compile_fail/ch05_capturing_to_fn_pointer.rs:6:41
  |
6 |     let scale: fn(i32) -> i32 = |x| x * factor;
  |                                         ^^^^^^ `factor` captured here
```

The main label says "expected fn pointer, found closure", and the note explains
why: "closures can only be coerced to `fn` types if they do not capture any
variables", with the culprit marked: "`factor` captured here". A function
pointer is only an address; there is nowhere to put `factor`.

Keep both representations in mind, because frameworks use both. A function
item's type is the most precise information the compiler has about a function,
and frameworks keep it as long as they can, to let the compiler see the
signature. A function pointer is what they turn it into when they have to store
many different functions in one place. Chapter 8 shows axum doing exactly that.

## The three `Fn` traits

How can a generic function accept "any function" when every function has its
own type? Through traits. Every function item, every function pointer and every
closure implements some of the three traits `FnOnce`, `FnMut` and `Fn`, and a
generic function asks for one of them.

The three traits differ in how the callee may be called:

| Trait | Called through | Promise | Can be called |
|---|---|---|---|
| `FnOnce` | `self` | may consume its captures | once |
| `FnMut` | `&mut self` | may change its captures | many times, not at once |
| `Fn` | `&self` | only reads its captures | many times, even at once |

Each is a supertrait of the next: every `Fn` is also `FnMut`, and every `FnMut`
is also `FnOnce`. A function that *receives* a callable picks the weakest trait
it can live with: if it calls the callable once, it should ask for `FnOnce`,
because then every callable qualifies.

For a closure, the compiler decides which traits it implements by looking at
what the body does with each captured variable.
`code/examples/ch05_fn_traits.rs` defines one caller per trait:

```rust
/// Calls `f` once: accepts every closure.
fn call_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

/// Calls `f` twice, and `f` may change its captures.
fn call_mut_twice<F: FnMut() -> String>(mut f: F) -> String {
    f();
    f()
}

/// Calls `f` twice through a shared reference.
fn call_twice<F: Fn() -> String>(f: F) -> String {
    f() + " " + &f()
}
```

and three closures, one of each kind:

```rust
let greeting = String::from("hello");
// Moves `greeting` out of its capture: can run only once.
let consume = move || greeting;

let mut count = 0;
// Changes its capture: can run many times, but needs `&mut`.
let mut counter = || {
    count += 1;
    format!("count = {count}")
};

let name = String::from("world");
// Only reads its capture.
let read = || format!("name = {name}");
```

`consume` returns `greeting` itself, moving it out of the closure: after one
call there is nothing left to return, so it implements only `FnOnce`. `counter`
modifies `count`, so it needs `&mut` access to its captures: `FnMut` (and
`FnOnce`). `read` only reads `name`: `Fn`, and therefore all three.

```rust
println!("{}", call_once(consume));
println!("{}", call_mut_twice(&mut counter));
println!("{}", call_twice(&read));
// A `Fn` closure is also `FnMut` and `FnOnce`:
println!("{}", call_mut_twice(&read));
println!("{}", call_once(read));
```

```text
hello
count = 2
name = world name = world
name = world
name = world
```

Notice that `counter` and `read` are passed as `&mut counter` and `&read`. The
standard library implements the `Fn` traits for references too: `&F` implements
`Fn` (and so `FnMut` and `FnOnce`) whenever `F` does, and `&mut F` implements
`FnMut` whenever `F` does. That is how you lend a closure to a function without
giving it away. Chapter 11 will meet these impls again, at the heart of Bevy's
system functions.

What happens when the closure does not do what the bound asks? Here a counter,
which mutates its capture, is given to `call_twice`, which wants `Fn`
(`code/compile_fail/ch05_fnmut_not_fn.rs`):

```rust
pub fn caller() -> u32 {
    let mut count = 0;
    let counter = || {
        count += 1;
        count
    };
    call_twice(counter)
}
```

```text
error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
  --> compile_fail/ch05_fnmut_not_fn.rs:10:19
   |
10 |     let counter = || {
   |                   ^^ this closure implements `FnMut`, not `Fn`
11 |         count += 1;
   |         ----- closure is `FnMut` because it mutates the variable `count` here
...
14 |     call_twice(counter)
   |     ---------- ------- the requirement to implement `Fn` derives from here
   |     |
   |     required by a bound introduced by this call
   |
note: required by a bound in `call_twice`
  --> compile_fail/ch05_fnmut_not_fn.rs:3:18
   |
 3 | fn call_twice<F: Fn() -> u32>(f: F) -> u32 {
   |                  ^^^^^^^^^^^ required by this bound in `call_twice`
```

This diagnostic is a model of clarity, and worth reading in full once. The
headline states the conflict: a closure that implements only `FnMut` where `Fn`
was expected. The label on the closure says "this closure implements `FnMut`,
not `Fn`"; the label on `count += 1` says why: "closure is `FnMut` because it
mutates the variable `count` here". Then two labels on the call: the bound was
"introduced by this call", and "the requirement to implement `Fn` derives from
here". The note points at the bound itself, `F: Fn() -> u32` in `call_twice`.
Cause, consequence and source of the requirement, each with an arrow.

(If you pass the closure directly, `call_twice(|| { count += 1; count })`, the
compiler infers the closure's kind from the bound instead, and reports a
different error, E0594, "cannot assign to `count`, as it is a captured variable
in a `Fn` closure". Same problem, seen from the other side.)

### The arguments are one tuple

Here is the fact that this book leans on most. The `Fn` traits are not
really written with parentheses. `Fn(A, B) -> R` is a piece of syntax sugar that
only these three traits are allowed to use. The real trait has one type
parameter, and that parameter is a *tuple* of all the argument types. The
declaration of `FnOnce` in the standard library's source (rust-src for Rust
1.100.1, `library/core/src/ops/function.rs`) is:

```rust
pub const trait FnOnce<Args: Tuple> {
    /// The returned type after the call operator is used.
    #[lang = "fn_once_output"]
    #[stable(feature = "fn_once_output", since = "1.12.0")]
    type Output;

    /// Performs the call operation.
    #[unstable(feature = "fn_traits", issue = "29625")]
    extern "rust-call" fn call_once(self, args: Args) -> Self::Output;
}
```

`Args: Tuple` says it in the type system: the arguments are one value, a tuple.
`Output`, the return type, is an associated type. So `F: Fn(A, B) -> R` means
`F: Fn<(A, B), Output = R>`, a function of two arguments is a function of one
pair, and a function of no arguments is a function of the empty tuple `()`.

You cannot write the desugared form on stable Rust
(`code/compile_fail/ch05_parenthesized_sugar.rs`):

```rust
pub fn call<F: Fn<(u8,), Output = u8>>(f: F) -> u8 {
    f(1)
}
```

```text
error[E0658]: the precise format of `Fn`-family traits' type parameters is subject to change
 --> compile_fail/ch05_parenthesized_sugar.rs:5:16
  |
5 | pub fn call<F: Fn<(u8,), Output = u8>>(f: F) -> u8 {
  |                ^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: see issue #29625 <https://github.com/rust-lang/rust/issues/29625> for more information
help: use parenthetical notation instead
  |
5 - pub fn call<F: Fn<(u8,), Output = u8>>(f: F) -> u8 {
5 + pub fn call<F: Fn(u8) -> u8>(f: F) -> u8 {
  |
```

Error E0658 is the compiler's code for "this is an unstable feature". The
headline explains why it is unstable: "the precise format of `Fn`-family traits'
type parameters is subject to change". The `help`, "use parenthetical notation
instead", translates your bound back into the sugar: the line marked `-` is the
one you wrote, and the line marked `+` has `Fn(u8) -> u8` in its place. The
`Tuple` trait, the `extern "rust-call"` calling convention and the ability to
implement the `Fn` traits for your own types (`fn_traits`, `unboxed_closures`)
are all unstable for the same reason. Chapter 6 shows what you could do with
them on nightly, and why that matters.

Even on stable, the tuple shows through in diagnostics. When callbacks with
different signatures meet (you will see the whole program at the end of this
chapter), the compiler reports the mismatch like this:

```text
error[E0308]: mismatched types
  --> compile_fail/ch05_mixed_signatures.rs:16:9
   |
16 |         Box::new(add) as Box<dyn Fn(i32, i32) -> i32>,
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected a tuple with 1 element, found one with 2 elements
```

"expected a tuple with 1 element, found one with 2 elements": the compiler
compared the argument tuples, `(&str,)` and `(i32, i32)`.

Why does this matter so much? Because a single type parameter that holds *all*
the arguments is exactly what a framework needs to talk about "a function whose
arguments are `T`" without knowing how many there are. Chapter 6 turns this
observation into the tag parameter; Chapter 7 builds a framework on it.

## Inference can read a function's signature

Now the key experiment. A generic function with a bound `F: Fn(A) -> R`, where
`A` and `R` are *also* generic parameters, does not tell the compiler what `A`
and `R` are. The compiler has to find out, and the only place it can look is
the type of the function you pass. `code/examples/ch05_signature_of.rs` turns
that into a tool: two helpers that print the types inference found.

```rust
/// The signature of a one-argument function, as inference sees it.
fn signature_of_1<F, A, R>(_: &F) -> String
where
    F: Fn(A) -> R,
{
    format!("fn({}) -> {}", type_name::<A>(), type_name::<R>())
}

/// The same for two arguments: a second helper, with a second bound.
fn signature_of_2<F, A, B, R>(_: &F) -> String
where
    F: Fn(A, B) -> R,
{
    format!(
        "fn({}, {}) -> {}",
        type_name::<A>(),
        type_name::<B>(),
        type_name::<R>()
    )
}
```

The helpers take the function by reference and never call it. They only use
the type parameters, through `std::any::type_name`. Here are some functions to
inspect:

```rust
fn parse_port(s: &str) -> u16 {
    s.parse().unwrap_or(80)
}

fn area(width: f64, height: f64) -> f64 {
    width * height
}

struct User {
    name: String,
}
```

```rust
let greet = |user: &User, excited: bool| {
    format!("hello, {}{}", user.name, if excited { "!" } else { "" })
};

println!("parse_port: {}", signature_of_1(&parse_port));
println!("area:       {}", signature_of_2(&area));
println!("greet:      {}", signature_of_2(&greet));
println!("i32::pow:   {}", signature_of_2(&i32::pow));
```

Before you look at the output: will this compile at all? You never wrote down
`A`, `B` or `R` anywhere.

```text
parse_port: fn(&str) -> u16
area:       fn(f64, f64) -> f64
greet:      fn(&ch05_signature_of::User, bool) -> alloc::string::String
i32::pow:   fn(i32, u32) -> i32
```

It compiles, and the output is each function's signature, recovered by
inference. Follow what the compiler did for the closure. `greet` has a type
that no one can name; call it `{closure}`. The call
`signature_of_2(&greet)` creates the obligation `{closure}: Fn(A, B) -> R`, with
three unknown types. The compiler looks at what it knows about `{closure}`: it
was written with parameters `&User` and `bool`, and its body returns a `String`.
The only way to satisfy the obligation is `A = &User`, `B = bool` and
`R = String`, so those become the answers, and `type_name` prints them. Nothing
here is special to `type_name`: once `A` is known, any trait bound on `A` can be
checked, and any function of `A` can be called.

A function item is even simpler. For `signature_of_1(&parse_port)` the compiler
had to satisfy `fn(&str) -> u16 {parse_port}: Fn(A) -> R`. The function item
implements `Fn(&str) -> u16` and nothing else, so `A` must be `&str` and `R`
must be `u16`. The same works for a method used as a function (`i32::pow`, whose
exponent is a `u32`).

Take a moment with this, because it is the hinge of the book. **A bound on a
function type lets the compiler read the function's parameter types and pass
them to you as type parameters.** Once you have `A` as a type parameter, you can
ask for more: `A: FromRequest`, `A: SystemParam`, `A: FromStr`. That is, you can
require that every argument be something you know how to produce, and you can
call code that produces it. Every framework in Part III does exactly this.

But look at the two helpers again. `signature_of_1` handles functions of one
argument and `signature_of_2` functions of two. Can one helper handle both? Try
the obvious thing: call `signature_of_2` with a one-argument function. The
compiler rejects the call (Exercise 2 asks you to predict and read the error): a
bound fixes the number of arguments.
To accept functions of any arity, you need one bound per arity, and something
that chooses among them. In Rust, "something that chooses among several
implementations" is a trait with several impls. The next chapter shows why the
obvious way to write those impls fails, and the trick that makes it work.

## Where a closure's parameter types come from

Closures add one complication. A function item has a written signature; a
closure's parameters may have no annotations, and the compiler must find their
types somewhere. It has three places to look: the bound of the function the
closure is passed to, how the closure is used later, and annotations you wrote.
`code/examples/ch05_closure_inference.rs` has two consumers:

```rust
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

fn measure<F: Fn(&str) -> usize>(f: F) -> usize {
    f("overloading")
}
```

When a closure is written directly as an argument, its signature comes from the
bound:

```rust
// `x: i32` comes from the bound `F: Fn(i32) -> i32`.
println!("{}", apply(|x| x + 1, 41));
// `s: &str`, for any lifetime, comes from `F: Fn(&str) -> usize`.
println!("{}", measure(|s| s.len()));
```

In `apply(|x| x + 1, 41)`, `x` is an `i32` because `F: Fn(i32) -> i32` says so.
In `measure(|s| s.len())`, `s` is a `&str`, and more precisely a `&str` of *any*
lifetime: the bound `Fn(&str) -> usize` is shorthand for
`for<'a> Fn(&'a str) -> usize`, "callable with a `&str` that lives for any
lifetime `'a`". This `for<..>` form is called a *higher-ranked* bound. The
closure written in place is checked against it from the start. You will not need
to write `for<'a>` yourself until Bevy forces it on us in Chapter 11.

A closure stored in a variable first is inferred from what happens to it later:

```rust
// Not passed directly: `x` stays unknown until the closure is used.
let add_one = |x| x + 1;
println!("{}", apply(add_one, 1));
```

`add_one`'s parameter type is unknown when the closure is created; `x + 1` does
not settle it (many types support `+`). It is settled when `add_one` is passed to
`apply`. That works because nothing in the closure's body needs the type
earlier. A method call does:

```rust
pub fn caller() -> usize {
    let len = |s| s.len();
    measure(len)
}
```

```text
error[E0282]: type annotations needed
  --> compile_fail/ch05_closure_needs_annotation.rs:10:16
   |
10 |     let len = |s| s.len();
   |                ^  - type must be known at this point
   |
help: consider giving this closure parameter an explicit type
   |
10 |     let len = |s: /* Type */| s.len();
   |                 ++++++++++++
```

The diagnostic is a short story. The headline, "type annotations needed",
points at the parameter `s`, and the label "type must be known at this point" is
on the `s` of `s.len()`, the receiver of the method call. To look up a method,
the compiler must know the receiver's type *at that point* of the body, and
nothing before it has said what `s` is; it does not look ahead to the call of
`measure`.
(This program is in `code/compile_fail/ch05_closure_needs_annotation.rs`.) The
`help` gives the fix, and the example uses it:

```rust
// A method call needs the type at once: annotate the parameter.
let len = |s: &str| s.len();
println!("{}", measure(len));
```

```text
42
11
2
11
```

For framework users the practical rule is: closures written in place as
handlers get their argument types from the framework's bounds only when those
bounds name the types. In the frameworks of this book they do not: the bounds
say `F: Fn(A, B)` with `A` and `B` unknown, because the framework is asking the
closure what it wants. So handler closures need annotated parameters
(`|Path(id): Path<u32>| ...`), which is exactly what you will write in
Chapter 8.

## What a closure is, besides callable

A closure is a value like any other, and the traits it implements besides the
`Fn` traits follow from its captures, field by field, as for a struct.
`code/examples/ch05_closure_captures.rs` checks them with four assertion
functions, which compile only if their argument's type implements the trait:

```rust
fn assert_clone<T: Clone>(_: &T) {}
fn assert_copy<T: Copy>(_: &T) {}
fn assert_send<T: Send>(_: &T) {}
fn assert_static<T: 'static>(_: &T) {}
```

```rust
// Captures nothing: like a unit struct.
let nothing = || 1;
assert_copy(&nothing);
assert_send(&nothing);
assert_static(&nothing);

// Moves an `i32` in: as `Copy` and `Send` as the `i32`.
let number = 7;
let copies_number = move || number + 1;
assert_copy(&copies_number);

// Moves a `String` in: `Clone` (String is), but not `Copy`.
let text = String::from("hello");
let owns_text = move || text.len();
assert_clone(&owns_text);
assert_send(&owns_text);
assert_static(&owns_text);

// Borrows a local: `Copy` (a shared reference is), but not `'static`.
let local = String::from("local");
let borrows_local = || local.len();
assert_copy(&borrows_local);
```

Every assertion in this program compiles:

```text
all assertions hold (14, 5)
```

Read the cases as rules. A closure that captures nothing is `Copy`, `Send` and
`'static`, like a unit struct. One that moves in an `i32` is `Copy` because the
`i32` is. One that moves in a `String` is `Clone` but not `Copy`, and it is
`'static` because it owns everything it uses. One that borrows `local` holds a
`&String`: shared references are `Copy`, so the closure is `Copy` too, but it
is not `'static`, because it must not outlive `local`.

The failing cases are compile-fail programs. A closure that captures an `Rc` is
not `Send` (`code/compile_fail/ch05_closure_not_send.rs`):

```rust
pub fn caller() {
    let shared = Rc::new(5);
    let uses_rc = move || *shared + 1;
    assert_send(&uses_rc);
}
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
  --> compile_fail/ch05_closure_not_send.rs:11:17
   |
10 |     let uses_rc = move || *shared + 1;
   |                   ------- within this `{closure@compile_fail/ch05_closure_not_send.rs:10:19: 10:26}`
11 |     assert_send(&uses_rc);
   |     ----------- ^^^^^^^^ `Rc<i32>` cannot be sent between threads safely
   |     |
   |     required by a bound introduced by this call
   |
   = help: within `{closure@compile_fail/ch05_closure_not_send.rs:10:19: 10:26}`, the trait `Send` is not implemented for `Rc<i32>`
note: required because `shared` is used within this closure
  --> compile_fail/ch05_closure_not_send.rs:10:28
   |
10 |     let uses_rc = move || *shared + 1;
   |                            ^^^^^^
note: required by a bound in `assert_send`
  --> compile_fail/ch05_closure_not_send.rs:5:19
   |
 5 | fn assert_send<T: Send>(_: &T) {}
   |                   ^^^^ required by this bound in `assert_send`
```

The labels walk from the closure to the field: the closure is the type "within"
which the problem lies (the label on `move ||`), the `help` names the field's
type, `Rc<i32>`, and the first note names the field itself, "required because
`shared` is used within this closure", with its arrow on `shared` in the
closure's body. That is the capture to change.

> [!NOTE]
> Rust 1.99 worded this note "required because it's used within this closure"
> and pointed it at the whole closure, not at the capture. With a compiler of
> that age, finding the capture that causes the error is up to you.

A closure that holds a mutable borrow is not `Clone`, because a clone would be a
second `&mut` to the same variable
(`code/compile_fail/ch05_closure_not_clone.rs`):

```rust
pub fn caller() {
    let mut total = 0;
    let add = || total += 1;
    assert_clone(&add);
}
```

```text
error[E0277]: the trait bound `&mut i32: Clone` is not satisfied in `{closure@compile_fail/ch05_closure_not_clone.rs:9:15: 9:17}`
  --> compile_fail/ch05_closure_not_clone.rs:10:18
   |
 9 |     let add = || total += 1;
   |               -- within this `{closure@compile_fail/ch05_closure_not_clone.rs:9:15: 9:17}`
10 |     assert_clone(&add);
   |     ------------ ^^^^ within `{closure@compile_fail/ch05_closure_not_clone.rs:9:15: 9:17}`, the trait `Clone` is not implemented for `&mut i32`
   |     |
   |     required by a bound introduced by this call
   |
   = note: `Clone` is implemented for `&i32`, but not for `&mut i32`
```

The note "`Clone` is implemented for `&i32`, but not for `&mut i32`" is the whole
explanation. (The rest of the diagnostic, omitted here, repeats the pattern of
the previous one: a note "required because `total` is used within this closure"
points at `total` in the closure's body, and another at the bound in
`assert_clone`. A final `help` suggests removing the `&` from `&add`; ignore it,
since `assert_clone` takes a reference.)

These rules matter for frameworks because frameworks ask for them. axum
requires every handler to be `Clone + Send + Sync + 'static`; Bevy requires
systems to be `Send + Sync + 'static`. A closure handler that captures an `Rc`
or borrows a local is rejected, with diagnostics that look like these two.

## Functions that return functions

Functions can also be results. Since a closure's type has no name you can
write, a function that returns one says only which trait the result implements,
with `impl Trait` in return position (`code/examples/ch05_returning_closures.rs`):

```rust
/// Returns a closure. The caller sees only "some type that implements
/// `Fn(i32) -> i32`"; there is still exactly one such type.
fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
```

`impl Fn(i32) -> i32` hides the closure's type from the caller, but does not
erase it: there is still exactly one concrete type behind it, the type of the
closure written in `adder`'s body, chosen by `adder` and not by the caller. So
two calls of `adder` return values of the *same* type, even though they capture
different numbers. A generic function can also take functions and return a new
one; here the bounds read the signatures of both arguments and chain them:

```rust
/// Takes two functions of any types and returns a third.
fn compose<F, G, A, B, C>(f: F, g: G) -> impl Fn(A) -> C
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
    move |a| g(f(a))
}
```

```rust
let add_two = adder(2);
let add_ten = adder(10);
println!("{} {}", add_two(1), add_ten(1));
println!(
    "same type: {}",
    type_id_of(&add_two) == type_id_of(&add_ten)
);

let doubled_length = compose(str::len, |n: usize| n * 2);
println!("{}", doubled_length("overloading"));
```

```text
3 11
same type: true
22
```

The second line compares the two closures returned by `adder` with `TypeId`:
same type. In `compose(str::len, |n: usize| n * 2)`, inference read `A = &str`
and `B = usize` off `str::len`, then checked that the closure accepts a `usize`;
had you passed `adder(2)`, which wants an `i32`, the compiler would have
rejected the call with "expected an `Fn(usize)` closure, found
`impl Fn(i32) -> i32`".

Finally, a closure may itself return a closure. Then the arguments arrive one at
a time:

```rust
// A closure that returns a closure: one argument at a time.
let add = |a: i32| move |b: i32| a + b;
let add_five = add(5);
println!("{} {}", add_five(1), add(1)(2));
```

```text
6 3
```

`add` takes `a` and returns a new closure that remembers `a` (the `move` makes
it own its copy) and waits for `b`. A function of two arguments has become a
chain of functions of one argument; this is called *currying*. It looks like a
curiosity here, but it is the key to Chapter 15, where a chain of one-argument
closures escapes the limit on the number of arguments that every framework in
this book has.

## Erasure, first look

So far every function kept its own type. To store several of them in one
collection, all elements need one type. For functions with the same signature
there are two ways to get one: the function pointer you have seen, which only
works for closures without captures, and a *trait object*, `dyn Fn(..)`, which
works for everything (`code/examples/ch05_boxed_callbacks.rs`):

```rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let suffix = String::from("!");
    let callbacks: Vec<Box<dyn Fn(&str) -> String>> = vec![
        Box::new(shout),
        Box::new(|s| s.chars().rev().collect()),
        Box::new(move |s| format!("{s}{suffix}")),
    ];
    for callback in &callbacks {
        println!("{}", callback("hello"));
    }
}
```

```text
HELLO
olleh
hello!
```

`Box<dyn Fn(&str) -> String>` is a pointer to some value of some type that
implements `Fn(&str) -> String`, together with a pointer to a table of that
type's methods (a *vtable*). The three elements have three different types, a
function item, a capture-free closure and a closure that owns a `String`, and
the box forgets all three. Forgetting a type behind a pointer like this is
called *erasure*. It is what every framework does in the end, after the types
have done their job.

But erasure keeps the signature. Here is what happens when the callbacks do not
share one (`code/compile_fail/ch05_mixed_signatures.rs`):

```rust
pub fn caller() -> usize {
    let callbacks = vec![
        Box::new(shout) as Box<dyn Fn(&str) -> String>,
        Box::new(add) as Box<dyn Fn(i32, i32) -> i32>,
    ];
    callbacks.len()
}
```

```text
error[E0308]: mismatched types
  --> compile_fail/ch05_mixed_signatures.rs:16:9
   |
16 |         Box::new(add) as Box<dyn Fn(i32, i32) -> i32>,
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected a tuple with 1 element, found one with 2 elements
   |
   = note: expected struct `Box<dyn for<'a> Fn(&'a str) -> String>`
              found struct `Box<dyn Fn(i32, i32) -> i32>`
```

The `vec!` needs one element type. The first element fixed it as
`Box<dyn for<'a> Fn(&'a str) -> String>` (notice the higher-ranked bound,
spelled out by the compiler), and the second element is a different trait
object: `dyn Fn(i32, i32) -> i32`. A trait object erases the *type* of the
function, but its trait still carries the argument tuple.

This is the problem the rest of Part II solves. A web framework wants to store
`hello()`, `show(Path<u32>)` and `create(State<Db>, Json<Note>)` in one router.
A scheduler wants to store `movement(Query<..>)` and `report(Res<Score>)` in one
schedule. Their signatures differ, by design. The solution has two parts. First,
while the type is still known, wrap each function in an adapter that has a
*common* signature, such as "take a request, return a response", by producing
each argument from the common input. Exercise 4 does this by hand, for three
functions. Second, erase the adapters, which now all have the same signature.
Writing the adapters by hand for every function would defeat the purpose; making
the compiler write them, for every function, from its signature, is what traits
with one impl per arity are for. That is Chapters 6 and 7.

## Common confusions

- **"A function name is a function pointer."** A function name is a function
  *item*, of a unique zero-sized type. It becomes a function pointer only when
  coerced to one, for example by an annotation. The difference is why two
  functions with the same signature cannot share an unannotated variable.
- **"Identical closures have the same type."** Every closure expression has its
  own type, even if two closures are character-for-character identical.
- **"`Fn` is the most general bound."** It is the most demanding one for the
  closure. For the caller's flexibility, ask for the weakest trait you can use:
  `FnOnce` if you call once, `FnMut` if you call repeatedly from one place.
- **"`F: Fn(A) -> R` with generic `A` makes the closure's parameter generic."**
  `A` is decided by the closure, not by the bound. The bound's job is to let the
  compiler read `A` off the closure; when nothing in the closure says what `A`
  is, inference fails.
- **"`impl Fn` in return position erases the closure's type."** It only hides
  it. Behind `impl Fn(i32) -> i32` there is one concrete type, chosen by the
  function, known to the compiler, and called without any indirection. Erasure
  is `Box<dyn Fn(i32) -> i32>`: a pointer, a vtable, and a type that is
  forgotten. That is why a function returning `impl Fn` cannot return two
  different closures from two branches, while one returning a `Box<dyn Fn>` can.
- **"The autoref trick of Chapter 4 can test any type."** Try it on a closure in
  the function that creates it (`code/compile_fail/ch05_probe_closure.rs`): the
  first tier is chosen even though its bound fails, and the compiler reports
  "`Rc<i32>` cannot be sent between threads safely" instead of falling back.
  When the method is looked up, the closure's captures have not been analyzed
  yet, so its traits are not known; the bound is checked later, and fails. Use
  assertion functions, as in this chapter, to test closures.

## Summary

- Every function item and every closure has its own unique type, zero-sized
  unless the closure captures something; a closure is laid out like a struct of
  its captures.
- Function pointers (`fn(A) -> R`) are one type for all functions with a given
  signature; function items and capture-free closures coerce to them.
- `FnOnce`, `FnMut` and `Fn` say how a callable may be called; the captures
  decide which a closure implements, and `&F`/`&mut F` implement them too.
- `Fn(A, B) -> R` is sugar for `Fn<(A, B), Output = R>`: the arguments form one
  tuple. The desugared form is unstable.
- A bound `F: Fn(A, B) -> R` with generic `A`, `B` and `R` lets inference read a
  function's signature. This is the mechanism every framework in this book is
  built on, but each bound fixes the number of arguments.
- A closure's parameter types come from the bound it is passed to, from later
  use, or from annotations; a method call needs the type at once.
- `Clone`, `Copy`, `Send` and `'static` of a closure follow from its captures.
- `impl Fn(..)` in return position hides one concrete closure type; closures
  that return closures take their arguments one at a time (currying).
- `Box<dyn Fn(..)>` erases a function's type but not its signature; functions
  with different signatures need adapters with a common signature first.

## Exercises

1. Predict the sizes, then run: a `move` closure that captures a `u8` and a
   `u64`; the same closure without `move` (capturing both by reference); a `move`
   closure that uses only the `u64`.
   *Hint:* a closure is laid out like a struct of its captures, with the same
   alignment rules, and captures only what its body uses.
2. Call `signature_of_2` from `code/examples/ch05_signature_of.rs` with
   `parse_port`, a one-argument function. Predict the error code and the labels.
   *Hint:* which bound fails, and what does it say about the number of
   arguments?
3. Make the counter of `code/compile_fail/ch05_fnmut_not_fn.rs` work with
   `call_twice`, which requires `Fn`, without changing `call_twice`.
   *Hint:* `Fn` closures may only read their captures through `&`; find a type
   that can be changed through a shared reference.
4. Put `add(a: i32, b: i32) -> i32`, `shout(s: &str) -> String` and
   `negate(flag: bool) -> bool` in one `Vec`, with a name each, so that a
   command line such as `add 2 40` can be dispatched to the right function.
   *Hint:* give every entry the common signature `Fn(&[&str]) -> Result<String,
   String>` and do the parsing inside each adapter. Notice how repetitive the
   adapters are: Chapter 7 makes the compiler write them.
5. A closure returns a captured `String` by value. Call it twice. Predict the
   diagnostic, including its two notes.
   *Hint:* which `Fn` trait does such a closure implement, and what does calling
   it do to the closure itself?
6. Write `twice(f)`, which returns a function that applies `f` two times, so
   that `twice(|x: i32| x + 3)(1)` is `7`. What must be true of `f`'s argument
   and return types? Can you call `twice(twice(..))`?
   *Hint:* return `impl Fn(T) -> T`, and let the bound on `f` say that it maps a
   `T` to a `T`.
