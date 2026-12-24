# Tuples and Lists from Crates

Chapter 13 wrote a procedural macro to produce one impl per arity, and
Chapter 15 wrote heterogeneous lists to need no arity at all. Both are general
tools that have nothing to do with web servers or games, so both exist as crates,
in several designs. In this chapter we give them our own problem: write the
handler impl of Chapter 7, for every arity, with as little machinery as possible.

Then we go one step further than any earlier chapter could. In Chapter 14, a
container of services looked up each argument of a handler at run time, and a
missing service was a run-time error. With an HList from a crate and a tuple
macro from another, we will build a container in which a missing service *does not
compile*. The compiler will search the list for us, and the record of its search
is a tag you can print.

**In this chapter you will learn:**
- how the `all_tuples!` you wrote compares with the one Bevy uses
- how `impl-trait-for-tuples`, `fortuples` and `typle` describe "an impl for every
  tuple", and which of them can express a handler
- why it matters whether the tuple is the implementing type or a parameter
- how to find an element of a list by its type, built by hand and then with frunk
- what the compiler says when the element is missing, and when there are two
- how to build dependency injection that is checked at compile time

## The same macro twice

Chapter 13 said that its `all_tuples!` was compatible with that of
`variadics_please`, the crate that Bevy uses. A claim like that should be a
program (`code/ecosystem/examples/ch20_all_tuples.rs`). One callback, in the
style of Chapter 13:

```rust
{{#include ../../code/ecosystem/examples/ch20_all_tuples.rs:callback}}
```

and two generators, each in a module with its own trait `ListItems`:

```rust
{{#include ../../code/ecosystem/examples/ch20_all_tuples.rs:generators}}
```

```rust
{{#include ../../code/ecosystem/examples/ch20_all_tuples.rs:calls}}
```

```text
{{#include ../../code/output/ch20_all_tuples.txt}}
```

The two lines that call the generators differ only in the crate's name. If you
need the macro in a project, depend on variadics_please 2.0.0: it is maintained
by the Bevy project, it also has the variants that number the elements, and it
handles documentation, which ours does not.

This design has one property that the next ones will give up: the callback is a
`macro_rules!`, with its `$(..),*` repetitions and its generated names. It can
express anything, and it reads like a macro. The other crates try to make "for
every tuple" read like Rust.

## The tuple as the implementing type

impl-trait-for-tuples 0.2.3 is an attribute on an impl. You write the impl once,
for a placeholder type (`code/ecosystem/examples/ch20_impl_for_tuples.rs`). The
context and the extractor trait are those of Chapter 7, made smaller:

```rust
{{#include ../../code/ecosystem/examples/ch20_impl_for_tuples.rs:trait}}
```

And here is "a tuple of extractors is an extractor", for one to twelve elements:

```rust
{{#include ../../code/ecosystem/examples/ch20_impl_for_tuples.rs:tuples}}
```

`Tuple` is not a type. The attribute replaces it with `(TupleElement0,)`,
`(TupleElement0, TupleElement1)` and so on, adds the bound `FromMessage` for each
element, and expands `#( .. ),*` inside `for_tuples!` once per element. The `?`
works as it does in ordinary code, so extraction stops at the first failure:

```rust
{{#include ../../code/ecosystem/examples/ch20_impl_for_tuples.rs:calls}}
```

```text
{{#include ../../code/output/ch20_impl_for_tuples.txt}}
```

This is Actix Web's half of the pattern: in Chapter 9, `FromRequest` was
implemented for tuples of extractors in the same way. Can the attribute also
write the *other* half, the impl for functions? Look at the shape we need:

```rust,ignore
impl<F, A, B> Handler<(A, B)> for F where F: Fn(A, B) -> String { .. }
```

The tuple is there, but it is a parameter of the trait. The implementing type is
`F`. Let us try (`code/compile_fail/ch20_impl_for_tuples_handler.rs`):

```rust
{{#include ../../code/compile_fail/ch20_impl_for_tuples_handler.rs:attempt}}
```

```text
{{#include ../../code/compile_fail/ch20_impl_for_tuples_handler.stderr:1:10}}
```

"Cannot find type `Tuple` in this scope." The attribute did not replace it. The
crate's README explains why: the placeholder's name "is taken from the self type
given to the implementation block". Our self type is `F`, so `F` was the
placeholder, and `Tuple` stayed an unknown name. (The suggestion to add a type
parameter would lead you further away.)

So the first question to ask of a tuple crate is where the tuple may stand.
`impl Trait for Tuple` covers `Debug`-like traits, extractors and Bevy's
`SystemParam`. The pattern of this book needs `impl Trait<Tuple> for F`.

## The tuple as a parameter

### `fortuples`: a template

fortuples 0.9.1 takes a template in the style of the `quote` crate, in which
`#Tuple` can stand anywhere
(`code/ecosystem/examples/ch20_fortuples_handler.rs`):

```rust
{{#include ../../code/ecosystem/examples/ch20_fortuples_handler.rs:traits}}
```

```rust
{{#include ../../code/ecosystem/examples/ch20_fortuples_handler.rs:template}}
```

`#Tuple` is the whole tuple, `#Member` its element types, and `#( .. ),*` repeats.
Notice `Fn(#(#Member),*)`: the elements are spread as the parameters of a
function, not wrapped as a tuple. That is the difference between `Fn(A, B)` and
`Fn((A, B))`, on which the whole pattern rests.

```rust
{{#include ../../code/ecosystem/examples/ch20_fortuples_handler.rs:calls}}
```

```text
{{#include ../../code/output/ch20_fortuples_handler.txt}}
```

Nine arities, from zero to eight, from one impl. This is step 4 of Chapter 7
without the macro of step 4.

### `typle`: a bound that does not exist

typle 0.13.0 goes furthest towards ordinary Rust
(`code/ecosystem/examples/ch20_typle_handler.rs`, with the same traits and the
same calls, and the same output):

```rust
{{#include ../../code/ecosystem/examples/ch20_typle_handler.rs:template}}
```

Read it aloud. "For `Args: Tuple`, where every component implements
`FromMessage`, and `F` is a function of the components." `Tuple` looks like a
trait, `Args<_>` like all components, and `Args<{i}>` like the `i`-th one. None of
that is Rust: the attribute rewrites the impl once for each length in `0..=8`.
But it is close to what the language would say if it had variadic generics
(Chapter 18), and components have an index, so you can say "the last one".
Exercise 3 uses that for axum's rule about the last argument.

### Which one

| | You write | The tuple may be | Handler impl | Needs |
|---|---|---|---|---|
| `variadics_please` 2.0.0 | a `macro_rules!` callback | anything | yes | macro fluency |
| `impl-trait-for-tuples` 0.2.3 | an impl for a placeholder | the implementing type | no | `for_tuples!` in the body |
| `fortuples` 0.9.1 | a template | anywhere in an impl | yes | `quote`-like syntax |
| `typle` 0.13.0 | an impl with a pretend bound | anywhere in an impl or function | yes | a little new syntax |

All of them generate the same thing in the end: a finite list of impls. They
share the arity cap, the compile-time cost and the wall of candidates in the
diagnostics (Chapters 13 and 18). They change how the source reads, not what the
compiler sees.

## Lists: finding an element by its type

Now the other road. An HList has one recursive definition and no cap
(Chapter 15). frunk 0.5.0 is the established crate for it. Its `HCons` and `HNil`
are the ones you wrote, with an `hlist!` macro for values and an `HList!` macro
for types, and with one operation we did not build: finding an element *by its
type*.

`code/ecosystem/examples/ch20_frunk_pluck.rs` has a list of three services:

```rust
{{#include ../../code/ecosystem/examples/ch20_frunk_pluck.rs:pluck}}
```

`pluck` takes the `Pool` out and returns it with the rest of the list. There is no
position in the call. How can a method know where the `Pool` is? The best way to
find out is to build it.

### Building `pluck`

A list is a head and a tail, so there are two cases: the element is the head, or it
is somewhere in the tail. In the second case, let the tail find it and put the head
back in front of what is left. Two cases, two impls
(`code/compile_fail/ch20_pluck_overlap.rs`):

```rust
{{#include ../../code/compile_fail/ch20_pluck_overlap.rs:impls}}
```

`Rest` is an associated type because it depends on where the element was. Before
you compile this in your head, consider the list `[u32, &str, u32]` and the
element `u32`. Which impl applies?

```text
{{#include ../../code/compile_fail/ch20_pluck_overlap.stderr}}
```

Both, so the compiler refuses the pair. Nothing in the second impl says that `Head`
is a different type from `Wanted`, and Rust has no way to write that. This is
Chapter 6 once more, and so is the cure: a trait parameter in which the two headers
differ. For functions we used the argument types. What distinguishes the two cases
here? The answer is in their comments, "the head" and "in the tail", so we make
types of them (`code/ecosystem/examples/ch20_pluck_by_hand.rs`):

```rust
{{#include ../../code/ecosystem/examples/ch20_pluck_by_hand.rs:tags}}
```

`There` has a parameter, because "in the tail" is only half of the information.
Where in the tail? The tail's own search knows, and its answer is the `I`:

```rust
{{#include ../../code/ecosystem/examples/ch20_pluck_by_hand.rs:impls}}
```

The bodies are the same as before. Only the headers changed: `Pluck<Wanted, Here>`
and `Pluck<Wanted, There<I>>` can never be the same trait, so nothing overlaps. The
caller does not write the index. It appears in no argument, and the compiler infers
it, exactly like the `T` of `Handler<T, S>`. So let us do what this book always
does with a tag, and print it. What do you expect for the three elements?

```rust
{{#include ../../code/ecosystem/examples/ch20_pluck_by_hand.rs:calls}}
```

```text
{{#include ../../code/output/ch20_pluck_by_hand.txt}}
```

Read `There<There<Here>>` as directions: go to the tail, go to the tail, it is the
head. The tag *is* the position, and the compiler found it by proof search.
Chapter 16 said that a tag is the proof the compiler found. Here the proof is a
number, counted in `There`s.

### frunk's version

These are the headers in frunk (frunk_core 0.5.0, `src/hlist.rs`, quoted without
the bodies):

```rust,ignore
impl<T, Tail> Plucker<T, Here> for HCons<T, Tail>

impl<Head, Tail, FromTail, TailIndex> Plucker<FromTail, There<TailIndex>> for HCons<Head, Tail>
where
    Tail: Plucker<FromTail, TailIndex>,
```

The names differ, and `Rest` is called `Remainder`. Otherwise it is the trait you
just wrote. The helper of our example asks frunk for its indices in the same way:

```rust
{{#include ../../code/ecosystem/examples/ch20_frunk_pluck.rs:helpers}}
```

```text
{{#include ../../code/output/ch20_frunk_pluck.txt:1:4}}
```

![The search for `Clock` in a list of three services: two impls to try at each step, and the path that succeeds is the inferred tag.](../images/ch20-pluck.svg)

The figure shows the search for the third element. At each step there are two impls
to try. `Here` fails twice, because the types are not equal, and the path that
succeeds is the tag. When the program runs, nothing is searched. For this list,
`pluck` is compiled to code that moves the fields it already knows.

### Several at once

`sculpt` takes a whole list of types, in any order, and applies `pluck` to each:

```rust
{{#include ../../code/ecosystem/examples/ch20_frunk_pluck.rs:sculpt}}
```

```text
{{#include ../../code/output/ch20_frunk_pluck.txt:5:6}}
```

The list left over from before was `[Config, Clock]`. We asked for `Clock`, then
`Config`. The first index, `There<Here>`, says that `Clock` was second. The
second says `Here`: once `Clock` was gone, `Config` was the head. Each index
refers to what the previous step left behind.

### When it is not there

The interesting part of a compile-time search is how it fails. First, a type that
is not in the list (`code/compile_fail/ch20_frunk_missing.rs`):

```rust
{{#include ../../code/compile_fail/ch20_frunk_missing.rs:pluck}}
```

```text
{{#include ../../code/compile_fail/ch20_frunk_missing.stderr:1:5}}
```

The obligation is about `HNil`, a type you did not write. That is the end of the
search: not in `Config`, not in `Pool`, and the empty list has nothing to offer.
The rest of the diagnostic shows frunk's four impls, and its last line retraces
the last step:

```text
{{#include ../../code/compile_fail/ch20_frunk_missing.stderr:26:26}}
```

When you see "`HNil: Plucker<X, _>` is not satisfied", read "there is no `X` in
the list". The name after `Plucker<` is the only part that matters.

### When there are two

Now the opposite: two elements of the type we ask for
(`code/compile_fail/ch20_frunk_duplicate.rs`):

```rust
{{#include ../../code/compile_fail/ch20_frunk_duplicate.rs:pluck}}
```

Would you expect the first `u32`, or an error?

```text
{{#include ../../code/compile_fail/ch20_frunk_duplicate.stderr:1:11}}
```

An error. "Cannot infer type of the type parameter `Index`": both `Here` and
`There<There<Here>>` are valid, and the note lists the two impls that lead to
them. This is inference by unique candidate from Chapter 16. Two proofs are as bad
as none, and the compiler does not prefer the shorter one. (The code is E0284 and
not E0283 because the equation that remained open was about an associated type,
`Remainder == _`.) The cure is the usual one, two different types; exercise 4
does it.

## A container the compiler checks

Put the pieces together. Chapter 14 built a dependency injection container: a map
from `TypeId` to a service, and an extractor `Inject<T>` that failed when the
service was not there. The failure was a value at run time, because a map does not
say in its type what it contains. An HList does.

The plan has three steps:

1. read the argument types off the handler, as a tuple: a tag, as always
2. turn the tuple into the HList of the same types
3. ask `Sculptor` to find all of them in the list of services

`code/ecosystem/examples/ch20_static_injection.rs` starts with step 1, a trait to
call a function with a tuple. fortuples writes its impls:

```rust
{{#include ../../code/ecosystem/examples/ch20_static_injection.rs:call}}
```

For step 2, frunk has a trait `Generic` whose associated type `Repr` is the HList
with the same elements, and it is implemented for tuples. Step 3 is a bound:

```rust
{{#include ../../code/ecosystem/examples/ch20_static_injection.rs:inject}}
```

Take the `where` clause slowly, because the whole program is in it. From `F` the
compiler infers `Args`, for example `(Clock, Config, Pool)`. `Args::Repr` is then
`HList![Clock, Config, Pool]`. The last bound asks for proof that `Deps` contains
all three, and `Indices` is that proof. Nobody ever writes `Args` or `Indices`.
There are two tags in this signature, one that keeps arities apart and one that
records where each service was found.

The handlers are plain functions, with their arguments in any order:

```rust
{{#include ../../code/ecosystem/examples/ch20_static_injection.rs:handlers}}
```

```rust
{{#include ../../code/ecosystem/examples/ch20_static_injection.rs:calls}}
```

```text
{{#include ../../code/output/ch20_static_injection.txt}}
```

`banner` uses one service of three, `report` uses all of them in another order
than the list's. There is no map, no `TypeId`, no `Result`, and no `unwrap`.

### The missing service

Now give a handler a service that the list does not have. To fit on a page, this
program has an `inject` for exactly two arguments
(`code/compile_fail/ch20_static_injection_missing.rs`):

```rust
{{#include ../../code/compile_fail/ch20_static_injection_missing.rs:inject}}
```

```text
{{#include ../../code/compile_fail/ch20_static_injection_missing.stderr:1:7}}
```

The error of `pluck`, at the call of `inject`: the label points at the list, and
the missing type is `Clock`. What was a run-time error in Chapter 14 is a red
underline in the editor.

Is this better? It depends on what you know when the program is compiled:

| | `TypeId` map (Chapter 14) | HList and `Sculptor` |
|---|---|---|
| a missing service | an error at run time | a compile error |
| two services of one type | the second replaces the first | a compile error where it is used |
| services chosen at run time | yes | no: the list is a type |
| the container's type | one fixed type | grows with every service, and appears in signatures |
| errors | your own message | trait-solver output, with `HNil` in it |

The last two rows are why frameworks rarely choose the second column. A router
that stores handlers needs one type for its context, and a type that lists every
service leaks into every function that passes it on. For a small program with a
fixed set of services, the compile-time version is hard to beat.

> [!NOTE]
> Two other crates represent lists as nested pairs, `(A, (B, (C, ())))`:
> tuple_list 0.1.3 and variadics 0.3.0, which is based on it. The recursion is
> the same; the types are tuples instead of `HCons`.

## Common confusions

- **"`Tuple` in `#[impl_for_tuples]` or `typle` is a trait I can use
  elsewhere."** It is a name the macro replaces. Outside the annotated item it
  means nothing.
- **"These crates remove the arity cap."** They move it into a number that is easy
  to change. Only recursion (HLists, currying) has no cap, and the function call
  at the end still has one: something must write `f(a, b, c)`.
- **"`pluck` looks for the element when the program runs."** The position is part
  of the type of the call. What runs is a move out of a known field.
- **"`HNil` in the error means my list is empty."** It means the search reached
  the end.
- **"With an HList I should list all handlers' services."** The list may have
  more than a handler needs, as `banner` shows. It may not have fewer, nor two of
  one type.

## Summary

- variadics_please's `all_tuples!` and the book's take the same callback. The
  other crates replace the callback with something closer to an impl.
- impl-trait-for-tuples needs the tuple as the implementing type, which is right
  for extractors and wrong for handlers. fortuples and typle accept
  `impl Handler<Tuple> for F`.
- All of them produce one impl per arity, with the usual cap and cost.
- `pluck` finds an element by type with two impls, one for the head and one for the
  tail. They overlap without a tag, and the inferred tag (`Here`, `There<Here>`, ...) is the element's
  position.
- A missing element is E0277 about `HNil`; a duplicated one is E0284, because two
  proofs exist.
- A tuple macro plus `Sculptor` gives dependency injection that the compiler
  checks, at the price of a container whose type lists its contents.

## Exercises

1. For the list `hlist![1_u8, "two", 3.0_f64, '4']`, predict the indices that
   `sculpt` infers for `HList![u8, &str]` and for `HList![char, u8]`. Then print
   them. *Hint:* each index is relative to what is left.

2. Write a trait `Encoded` with a constant `BYTES` and a method that appends the
   value to a `Vec<u8>`, implement it for `u8` and `u32`, and then for tuples with
   `#[impl_for_tuples]`. Do nested tuples work? *Hint:* `for_tuples!` can also
   produce a constant, with `+` between the elements.

3. Use typle to write axum's shape: all arguments but the last are taken from a
   `&Message`, and the last may consume the `Message`. *Hint:* `Args::LAST` is the
   index of the last component, and a bound may apply to a range of them.

4. Fix `ch20_frunk_duplicate` so that both numbers can be taken out, in either
   order, without annotations. *Hint:* a port is not a duration.

5. In `inject`, handlers receive their services by value, and `deps` is cloned for
   each call. Why can a handler not simply take `&Config`? Which part of the
   machinery would have to change? Change it. *Hint:* write down `Args` and
   `Args::Repr` for `fn(&Config) -> String`, and compare them with the types in the
   list. frunk lists have a method `to_ref`.
