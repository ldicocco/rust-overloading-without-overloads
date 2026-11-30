# Overloading on Argument Types

Suppose you are writing a small text-processing library, and you want a
function that splits a string in two around the first match of something:
`split_once_at("key=value", '=')` should give `("key", "value")`. Then a user
asks for a separator of more than one character, `split_once_at("key=>value",
"=>")`. Another wants "any of these characters", `split_once_at("a1b2", ['1',
'2'])`. A third wants to pass a predicate, `split_once_at("abc DEF", |c: char|
c.is_uppercase())`.

In Java you would write four methods called `splitOnceAt`, one per parameter
type. Chapter 1 showed that Rust will not let you. This chapter shows what you
write instead: one function, one trait, and one implementation of the trait per
kind of argument. You have used this design many times, because the standard
library is full of it, from `str::find` to `File::open`, from `+` to `[]`. Here
we build it on purpose, look at what the compiler does with it, and meet the
first rules that decide which implementations may coexist.

**In this chapter you will learn:**
- how to turn a set of overloads into a trait with one impl per argument type,
  step by step
- what monomorphization does with such a function, and how std keeps the cost
  down with an inner function
- how to read the E0277 error you get when no impl fits, and how to rewrite its
  message with `#[diagnostic::on_unimplemented]`
- that `str::find` and its relatives use exactly this design, with the
  `Pattern` trait
- why a closure passed to such a function sometimes needs a type annotation and
  sometimes does not
- how the conversion traits `Into` and `AsRef` give you "this parameter accepts
  several types" for free
- how operators and indexing are overloaded on the right-hand side, the same way
- how the same trait serves run-time choice too, behind `dyn`
- why some pairs of impls are rejected as overlapping (E0119) even though no type
  implements both today, and why others are accepted

## A trait is an overload set

We will build the function in five steps. Each step after the first adds one
kind of needle, and the function never changes. The whole program is in
`code/examples/ch02_needle_steps.rs`.

### Step 1: the trait and the function

First, say what every needle must be able to do. A needle finds itself in a
haystack and reports where, as a range of byte offsets:

```rust
{{#include ../../code/examples/ch02_needle_steps.rs:trait}}
```

The method takes `&mut self`, not `&self`, for a reason that will appear in
step 5: some needles need to change while they search. The function is generic
over the needle's type, and it only ever talks to the needle through the trait:

```rust
{{#include ../../code/examples/ch02_needle_steps.rs:function}}
```

Read the signature as a promise in both directions. To callers, it says: "you
may pass any `N`, as long as `N: Needle`". To the body, it says: "all you know
about `needle` is that it implements `Needle`". The body uses one method,
`find_in`, and slices the string around the result. That is the whole function.
It will never mention `char` or `&str`.

At this point the trait has no implementations, so no call can compile. The set
of overloads is empty. Every step from now on adds one member.

### Step 2: characters

```rust
{{#include ../../code/examples/ch02_needle_steps.rs:char}}
```

A character finds itself with the standard library's `str::find`, and the match
is as long as the character's UTF-8 encoding, which is why the end of the range
is `start + self.len_utf8()` rather than `start + 1`. This impl is the Rust
counterpart of Java's `splitOnceAt(String s, char c)`.

### Step 3: strings

```rust
{{#include ../../code/examples/ch02_needle_steps.rs:str}}
```

The impl is for `&str`, a reference, not for `str`. The function takes its needle
by value, `needle: N`, and a value must have a size known at compile time, which
`str` does not have. A string literal such as `"=>"` has type `&'static str`, and
`&str` is the type users will pass.

### Step 4: sets of characters

```rust
{{#include ../../code/examples/ch02_needle_steps.rs:array}}
```

This impl is itself generic: `const N: usize` makes it cover arrays of every
length at once, `[char; 1]`, `[char; 2]`, and so on. One impl can describe many
types. Keep that in mind; in step 5 we go much further.

### Step 5: predicates

```rust
{{#include ../../code/examples/ch02_needle_steps.rs:closure}}
```

This is a *blanket impl*: an impl for every type `F` that satisfies a bound, here
"every type that can be called as a function from `char` to `bool`". Every
closure has its own type (Chapter 1), so no finite list of impls could cover
closures; a blanket impl covers all of them, present and future, plus function
items such as `char::is_alphanumeric` and function pointers. This is also where
`&mut self` pays off: a closure that keeps a counter is an `FnMut`, and calling
it requires mutable access to its captured state.

### Calling it

Here are five calls. Before you look at the output, predict each result; the
interesting ones are the array and the last line.

```rust
{{#include ../../code/examples/ch02_needle_steps.rs:calls}}
```

```text
{{#include ../../code/output/ch02_needle_steps.txt}}
```

The array `['1', '2']` matched the first character that is *either* `'1'` or
`'2'`, so the split happens at `'1'` and the `'2'` stays in the second half. The
last call finds no `'#'`, `find_in` returns `None`, and the `?` in
`split_once_at` turns that into `None` for the whole call.

### What the compiler did

Each call names `split_once_at` and passes a needle of a different type: `char`,
`&str`, `[char; 2]`, the anonymous type of the closure, and `char` again. For
each distinct type, the compiler creates a copy of `split_once_at` with `N`
replaced by that type, and in each copy, `needle.find_in(s)` is a direct call
to the matching impl. This is *monomorphization*, introduced in Chapter 1: four
copies here (the two `char` calls share one), each as fast as a function written
by hand for its needle type.

So the effect is the same as overloading: one name at the call site, different
code depending on the argument's type, chosen at compile time. The difference is
where the choice lives. In Java, the compiler chooses among *definitions of the
function*. In Rust there is one definition of the function, and the compiler
chooses among *implementations of a trait*, by the type `N`. That difference
shows up in three places:

- **Openness.** Another module, or another crate, can add a needle type with one
  more impl, without touching `split_once_at`. (Chapter 6 explains exactly who
  is allowed to add which impls.)
- **Uniformity.** All the variants share one signature. A Java overload could
  return a different type for each parameter type; here, every needle produces
  an `Option<(&str, &str)>`. Associated types relax this when needed, as the
  operators below show.
- **Errors.** When no impl fits, the compiler can say exactly which bound failed.

## When no impl fits

Let us pass something that is not a needle: a single byte
(`code/compile_fail/ch02_no_impl.rs`, which has only the `char` and `&str`
impls):

```rust
{{#include ../../code/compile_fail/ch02_no_impl.rs:caller}}
```

```text
{{#include ../../code/compile_fail/ch02_no_impl.stderr}}
```

This is E0277, the error you will read most often in this book, so let us take
it apart once, carefully.

- The headline, "the trait bound `u8: Needle` is not satisfied", is the whole
  story in one line: some code required `u8` to implement `Needle`, and it does
  not.
- The caret is under `byte`, the argument whose type is wrong, with the label
  "the trait `Needle` is not implemented for `u8`".
- The dashes are under `split_once_at`, with the label "required by a bound
  introduced by this call": the requirement did not come from `byte` itself but
  from the function being called.
- The `help` lists "other types" that do implement `Needle`, pointing at their
  impls: `char` and `&str`. This is the closest thing Rust has to "candidates
  were...": not a list of overloads, but a list of impls.
- The final `note` points at the bound in the signature, `N: Needle`, "required
  by this bound in `split_once_at`".

Two things are missing that you might have expected. There is no mention of
`find_in`, the method the body calls: the body is not checked again at each call,
only the signature. And there is no attempt to convert the `u8` into a `char`,
although that conversion exists (`char::from(b'=')`). As in Chapter 1, no
conversion happens behind your back.

### Writing a better message

The diagnostic is accurate, but it is written in the vocabulary of the type
system. For users of a library, "`u8` cannot be used as a needle" would be
clearer. Since Rust 1.78, the author of a trait can supply that text with the
`#[diagnostic::on_unimplemented]` attribute
(`code/compile_fail/ch02_custom_message.rs`):

```rust
{{#include ../../code/compile_fail/ch02_custom_message.rs:attribute}}
```

The call is the same as before. The diagnostic is not:

```text
{{#include ../../code/compile_fail/ch02_custom_message.stderr}}
```

The headline is now the `message`, with `{Self}` replaced by the type that lacks
the impl, `u8`. The caret's label is the `label`. The note is the `note`. The
rest is unchanged: the original wording survives as a `help` line ("the trait
`Needle` is not implemented for `u8`"), and the list of implementing types and
the pointer to the bound are still there.

The attribute changes text, never rules: the same programs compile and the same
programs are rejected. It is a lint-like hint that compilers may ignore, which is
why it lives in the `diagnostic` namespace. Framework authors rely on it heavily,
because their errors otherwise talk about traits users have never heard of. In
axum 0.8.9, the `Handler` trait (in `src/handler/mod.rs`) carries the attribute
with a note that suggests `#[axum::debug_handler]`, and the miniature in
`code/crates/mini-axum` does the same. Chapter 18 looks at the attribute's other
options.

## The standard library's version: `Pattern`

The design of `Needle` is not invented for this book. `str::find`, `split_once`,
`trim_matches`, `starts_with` and more than twenty other string methods accept the
same kinds of arguments, through a trait called `Pattern`
(`code/examples/ch02_std_pattern.rs`):

```rust
{{#include ../../code/examples/ch02_std_pattern.rs:find}}
```

```text
{{#include ../../code/output/ch02_std_pattern.txt:1:7}}
```

In the 1.100 standard library, `str::find` is declared as
`pub fn find<P: Pattern>(&self, pat: P) -> Option<usize>` (in
`library/core/src/str/mod.rs`), and `library/core/src/str/pattern.rs` implements
`Pattern` for `char`, `&str`, `&&str`, `[char; N]`, `&[char; N]`, `&[char]` and,
with a blanket impl, every `F` where `F: FnMut(char) -> bool`; `alloc` adds
`&String`. It is the same overload set as ours, a little larger. The same trait
serves the other methods:

```rust
{{#include ../../code/examples/ch02_std_pattern.rs:others}}
```

```text
{{#include ../../code/output/ch02_std_pattern.txt:8:10}}
```

There is one difference you can feel. You can *use* `Pattern` on stable Rust,
but you cannot name it in your own code or implement it for your own types: the
module `core::str::pattern` is unstable (feature `pattern`). The standard
library keeps the right to change the trait. Our `Needle` has no such
restriction, which is the other reason it is worth knowing how to build one.

### Closures, and when their parameter type is known

Look again at the calls. Every closure we passed had an annotated parameter,
`|c: char|`. Is that necessary? The answer is "sometimes", and the reason says a
lot about how the compiler handles a trait-dispatched parameter
(`code/examples/ch02_closure_inference.rs`, which has the `char` and closure
impls of `Needle`):

```rust
{{#include ../../code/examples/ch02_closure_inference.rs:calls}}
```

```text
{{#include ../../code/output/ch02_closure_inference.txt}}
```

The first call has no annotation and works. Now remove the annotation from the
second call, so that it reads `|c| c.is_uppercase()`
(`code/compile_fail/ch02_closure_needs_type.rs`):

```rust
{{#include ../../code/compile_fail/ch02_closure_needs_type.rs:caller}}
```

```text
{{#include ../../code/compile_fail/ch02_closure_needs_type.stderr}}
```

The error is E0282, "type annotations needed". The caret is under the parameter
`c`; the dash under `c` in the body says "type must be known at this point";
and the help offers to annotate the parameter.

Why does `|c| c > 'b'` work and `|c| c.is_uppercase()` not? The compiler checks
the body of a closure when it reaches the closure, and at that moment all it
knows about `split_once_at`'s parameter is the bound `N: Needle`. That bound
says nothing about closures or arguments, so the type of `c` is still an unknown,
an *inference variable*. In the first closure, `c > 'b'` is an operator, and an
operator only records an obligation, "the type of `c` must be comparable with a
`char`", which can be settled later. In the second, `c.is_uppercase()` is a
method call, and to find a method the compiler must know the type now. Later,
once the whole call has been seen, the compiler looks for an impl of `Needle`
for the closure's type. Of the impls of `Needle`, only the blanket impl for
`F: FnMut(char) -> bool` can apply to a closure, so it is chosen, and its bound
fixes the parameter type to `char`, too late for a method call, in time for an
operator.

The third line shows that `str::find` behaves the same way: the standard
library's documentation of `Pattern` uses closures like `|ch| ch > 'd'` without
annotation, and the same closure with a method call needs one. Chapter 5
returns to how closures get their signatures, and Chapter 6 to the rule at work
here: the compiler can infer types from the one impl that is able to apply.

## Conversion traits are overloading too

Another family of "this parameter accepts several types" is so common that it
rarely gets a name: the conversion traits (`code/examples/ch02_conversions.rs`).

```rust
{{#include ../../code/examples/ch02_conversions.rs:into}}
```

```rust
{{#include ../../code/examples/ch02_conversions.rs:asref}}
```

`Into<String>` means "can be turned into a `String`". It is implemented, through
`From`, for `&str`, `String` itself, `Cow<str>`, `Box<str>`, `char` and more, so
`greeting` accepts all of them. `AsRef<str>` means "can be viewed as a `&str`
without copying", and `AsRef<Path>` "can be viewed as a `&Path`", which `&str`,
`String`, `PathBuf`, `OsString`, `&Path` and others can. The calls:

```rust
{{#include ../../code/examples/ch02_conversions.rs:calls}}
```

```text
{{#include ../../code/output/ch02_conversions.txt}}
```

These are overload sets in exactly the sense of this chapter: one function, many
argument types, one impl of a trait per type. Two notes on using them well.

- **Choose the trait by what the body needs.** If the function keeps the value,
  ask for `Into<String>`: a caller who has a `String` hands it over without a
  copy, and a caller with a `&str` pays for the allocation that someone had to
  make anyway. If the function only looks, ask for `AsRef<str>`: no caller pays
  for anything. `greeting` keeps its argument; `shout` and `extension_of` only
  look.
- **`impl Trait` in argument position is a generic parameter without a name.**
  `fn greeting(name: impl Into<String>)` is the same as
  `fn greeting<T: Into<String>>(name: T)`, except that callers cannot write the
  type with a turbofish, `greeting::<&str>(..)`. For functions whose type
  parameters are never written by callers, that is no loss.

### The cost, and the inner-function trick

Monomorphization makes each copy fast, but it makes copies. A large generic
function used with five argument types is compiled five times. When the type
only matters for the first line, the conversion, the standard library uses a
trick: an inner, non-generic function holds the real work, and the generic shell
only converts (`code/examples/ch02_inner_function.rs`):

```rust
{{#include ../../code/examples/ch02_inner_function.rs:word_count}}
```

```rust
{{#include ../../code/examples/ch02_inner_function.rs:calls}}
```

```text
{{#include ../../code/output/ch02_inner_function.txt}}
```

The first line of `word_count` prints the name of `S` (with `type_name`, whose
format is for humans and may change between compiler versions), and you can see
three different copies of the shell: for `&str`, `&String` and `String`. But
`inner` is an ordinary function nested in the body, not a closure and not
generic: it is compiled once. Each copy of the shell is a conversion,
`text.as_ref()`, and a call (plus, here, the `println!` that shows which copy
runs). In the 1.100 standard library, `std::fs::read` (in
`library/std/src/fs.rs`) is written this way:

```rust,ignore
pub fn read<P: AsRef<Path>>(path: P) -> io::Result<Vec<u8>> {
    fn inner(path: &Path) -> io::Result<Vec<u8>> {
        // ... opens the file and reads it, five lines ...
    }
    inner(path.as_ref())
}
```

(The body of `inner` is abbreviated here.) The overload set costs one tiny copy
per argument type, and the real code exists once.

## Operators: overloading the right-hand side

The arithmetic operators are traits from `std::ops`, and their right-hand side
is a type parameter. `Mul<Rhs>` is "can be multiplied by an `Rhs`", with an
associated type `Output` for the result. That one parameter is enough to give
`*` several meanings for one type (`code/examples/ch02_operators.rs`):

```rust
{{#include ../../code/examples/ch02_operators.rs:v2}}
```

```rust
{{#include ../../code/examples/ch02_operators.rs:calls}}
```

```text
{{#include ../../code/output/ch02_operators.txt:1:3}}
```

Three impls, three meanings: a vector times a number, a number times a vector,
and a vector times a vector. The last one shows something our `Needle` could
not do: its result has a different type, `f64`, because `Output` is an associated
type that each impl chooses. The operator is overloaded on *both* operands, the
left one by the type that implements the trait and the right one by the trait's
parameter, and the result type follows from the impl that was picked.

Look at the second impl, `impl Mul<V2> for f64`. Neither the trait `Mul` nor the
type `f64` belongs to us. Rust allows the impl anyway, because our own type `V2`
appears in it, as the trait's parameter. The rules that decide this are the
*orphan rules*, and they are what keeps two crates from writing conflicting
impls; Chapter 6 explains them.

The standard library overloads operators the same way:

```rust
{{#include ../../code/examples/ch02_operators.rs:std}}
```

```text
{{#include ../../code/output/ch02_operators.txt:4}}
```

`String + &str` works because of `impl Add<&str> for String`, and
`Duration * u32` because of `impl Mul<u32> for Duration`. There is no
`impl Add<String> for String`; Chapter 3 runs into its absence.

### Indexing

`[]` is the trait `Index<Idx>`, and its parameter is the type of the index. That
is how a slice accepts both `v[3]` and `v[1..4]`: the standard library implements
`Index<I>` for `[T]` for every `I: SliceIndex<[T]>`, and implements `SliceIndex`
for `usize` and the range types. The same two-level design works for our own
types (`code/examples/ch02_index.rs`):

```rust
{{#include ../../code/examples/ch02_index.rs:text}}
```

```rust
{{#include ../../code/examples/ch02_index.rs:calls}}
```

```text
{{#include ../../code/output/ch02_index.txt}}
```

`TextIndex` is the overload set, with an impl per index type. `Index` gets one
blanket impl that forwards to it, so adding a fourth kind of index is one more
`TextIndex` impl and nothing else. Why not implement `Index<usize>`,
`Index<Range<usize>>` and `Index<&str>` directly? You could; the helper trait
pays off when the set is large or must be extended from outside, which is
exactly why the standard library has `SliceIndex`.

## The same set, chosen at run time

Everything so far was resolved at compile time. The same trait also works the
other way, with the choice made at run time, and it is worth seeing both side by
side, because the frameworks of Part III use both: static dispatch while a
handler is being checked, dynamic dispatch once it is stored.

Suppose the separators are not known when you write the code: a configuration
file lists them, and a line is split at the first one that matches. The needles
then have to live together in one collection, although their types differ. A
`Vec` has one element type, so we cannot have a `Vec` of "a `char`, a `&str` and
a closure". We can have a `Vec` of *boxed trait objects*
(`code/examples/ch02_dyn_needle.rs`, which has the `char`, `&str` and closure
impls of `Needle`):

```rust
{{#include ../../code/examples/ch02_dyn_needle.rs:list}}
```

`Box<dyn Needle>` is a pointer to some value whose type implements `Needle`,
plus a pointer to a table of that type's `Needle` methods, the *vtable*. Each
`Box::new(..)` converts a concrete needle into one: the type of the value is
forgotten, and only "it is a needle, and here are its methods" remains. The
function that uses them takes a `&mut dyn Needle`:

```rust
{{#include ../../code/examples/ch02_dyn_needle.rs:dyn_fn}}
```

It is not generic, so it is compiled once, and `needle.find_in(s)` looks up the
method in the vtable when it runs. The output:

```text
{{#include ../../code/output/ch02_dyn_needle.txt}}
```

The order of the vector matters: `"lhs=>rhs"` is split at `"=>"` because that
needle is tried before `'='`. That decision is made at run time, from the
contents of a vector, which no amount of static overloading could do.

Compare the two versions of the function:

| | `fn split_once_at<N: Needle>(.., needle: N)` | `fn split_once_at_dyn(.., needle: &mut dyn Needle)` |
|---|---|---|
| copies compiled | one per needle type | one |
| the impl is chosen | at compile time | at run time, through the vtable |
| needles of different types in one collection | no | yes |
| takes the needle by value | yes | no, through a pointer |

Two things make this possible, and both will matter later. First, the impls are
the same: nothing in `impl Needle for char` knows whether it will be called
statically or through a vtable. Second, the conversion from a concrete type to
`dyn Needle` happens at a point where the concrete type is still known, here
`Box::new('=')`; afterwards the type is gone for good. Forgetting a type behind a
pointer like this is called *erasure*. Chapter 5 looks at it for functions, and
Chapter 7 uses it to store handlers of different types in one registry: checked
statically when they are registered, called dynamically when a message arrives.

## Two impls that might one day overlap

So far every impl we wrote coexisted peacefully with the others. Let us look at
one pair more closely: `impl Needle for char` and the blanket
`impl<F: FnMut(char) -> bool> Needle for F`. If `char` were a function from
`char` to `bool`, both impls would apply to it, and the compiler would not know
which to use. It is not, of course. But the compiler has to be sure that it never
will be.

Let us see what happens with a blanket impl over a different trait. Suppose we
want every string-like type to be a needle, and write the impl over `AsRef<str>`
(`code/compile_fail/ch02_upstream_may_add.rs`):

```rust
{{#include ../../code/compile_fail/ch02_upstream_may_add.rs:impls}}
```

Does `char` implement `AsRef<str>`? No. Does the program compile?

```text
{{#include ../../code/compile_fail/ch02_upstream_may_add.stderr}}
```

E0119, "conflicting implementations of trait `Needle` for type `char`". The
labels point at the two impls: "first implementation here" and "conflicting
implementation for `char`". And the note gives the reason: "upstream crates may
add a new impl of trait `std::convert::AsRef<str>` for type `char` in future
versions".

The compiler is not saying that the impls overlap today. It is saying that they
*could*, without any change to your code, if a future version of the standard
library (an "upstream crate" of yours) added `impl AsRef<str> for char`. Adding an
impl is normally allowed in a minor release of a library, and Rust does not want
a minor release of std to break your crate. So the rule, called *coherence*, is
stricter than "no type implements both today": it must be impossible for a type
to implement both in any future that upstream crates are allowed to produce.

Why, then, was the `FnMut` blanket impl accepted next to the `char` impl? Because
the standard library makes an exception for the function traits. In
`library/core/src/ops/function.rs`, `Fn`, `FnMut` and `FnOnce` are each marked:

```rust,ignore
#[fundamental] // so that regex can rely that `&str: !FnMut`
```

A `#[fundamental]` trait is one for which adding an impl to an existing type
counts as a breaking change. Since std promises never to make `char` (or `&str`)
a function, the compiler may reason "`char` does not implement `FnMut`, and never
will", and the two impls are allowed to coexist. The comment even says who asked
for it: the `regex` crate, whose patterns are overloaded exactly like our
needles. That is the first example of a theme that runs through the whole book:
which impls may coexist is decided not only by today's types but by what other
crates are allowed to do tomorrow. Chapter 6 takes these rules apart.

## Common confusions

- **"A `&String` should work wherever a `&str` works."** Usually it does,
  through deref coercion. But coercions happen only when the expected type is
  already known. For a generic parameter `N: Needle`, the expected type is `N`
  itself, so `&String` stays `&String`, and if there is no impl for it, the call
  fails. Exercise 1 shows the error and two fixes.
- **"The blanket impl is a fallback for types without a specific impl."** Rust
  has no such priority between impls on stable: impls must not overlap at all,
  and the compiler never chooses the "more specific" one. Chapter 4 shows how
  some libraries fake priority anyway.
- **"`on_unimplemented` makes the call work."** It changes the message, nothing
  else. A program that compiles with it compiles without it, and the other way
  round.
- **"`impl Trait` and a named type parameter are different features."** In
  argument position they mean the same thing; the only difference is that a
  caller cannot name the anonymous parameter with a turbofish.
- **"Any trait can be put behind `dyn`."** Only traits that are *dyn
  compatible* (formerly called object safe). A method with its own type
  parameters, for example, cannot be called through a vtable, because the vtable
  would need one entry per type argument. `Needle` qualifies: its one method has
  no type parameters and takes `&mut self`. A trait that requires `Sized` or
  `Clone` of its implementors does not qualify either; axum's `Handler` requires
  both (in axum 0.8.9, `pub trait Handler<T, S>: Clone + Send + Sync + Sized +
  'static`), which is one reason axum erases handlers by other means
  (Chapter 8).
- **"Trait-based overloading is slower than real overloading."** Each copy made
  by monomorphization calls its impl directly; there is no table and no check at
  run time. The cost is compile time and code size, which the inner-function
  trick reduces.

## Summary

- A set of overloads on an argument's type becomes one generic function plus a
  trait with one impl per type. Blanket impls (`impl<F: FnMut(char) -> bool>
  Needle for F`) and generic impls (`impl<const N: usize> Needle for [char; N]`)
  add whole families of types at once.
- Monomorphization compiles one copy of the generic function per argument type,
  each calling its impl directly. Keep the generic part small with an inner,
  non-generic function, as `std::fs::read` does.
- When no impl fits, E0277 names the failed bound, the type, the call that
  required it and the impls that exist. `#[diagnostic::on_unimplemented]`
  (since Rust 1.78) lets the trait's author rewrite the message, label and note.
- `str::find` and many string methods take any `P: Pattern`; the trait is usable
  but not implementable on stable.
- A closure passed as `N: Needle` gets its parameter type from the one impl that
  can apply, after its body has been checked: operators in the body are fine, a
  method call needs an annotation (E0282).
- The same trait works at run time: `Box<dyn Needle>` erases the needle's type
  behind a vtable, so needles of different types can share a collection, at the
  cost of one indirect call.
- `Into` and `AsRef` are ready-made overload sets: ask for `Into` when you keep
  the value, `AsRef` when you only look.
- Operators and indexing are traits with a type parameter for the right-hand
  side or the index, so one type can have several meanings for `*` or `[]`, and
  each impl can choose its own result type.
- Two impls are rejected (E0119) if a type *could* implement both in a future
  that upstream crates are allowed to produce. `#[fundamental]` traits such as
  `FnMut` are promised not to grow, which lets a blanket impl over them coexist
  with impls for concrete types.

## Exercises

1. A user calls `split_once_at("key=value", &separator)` with
   `let separator = String::from("=")`, against a version of `Needle` that has
   impls for `&str` but not for `&String`. Predict whether it compiles. If not,
   read the diagnostic, and fix it in two ways: once at the call site, once by
   adding an impl.
   *Hint:* deref coercion needs a known target type. What is the target type of a
   generic parameter?

2. Add an impl of `Needle` for `&[char]`, a slice of characters, and call
   `split_once_at` with `separators.as_slice()` where `separators` is a
   `Vec<char>`.
   *Hint:* the body is the same as for `[char; N]`; only the type changes.

3. Rewrite `extension_of` from `code/examples/ch02_conversions.rs` with the
   inner-function trick.
   *Hint:* the inner function takes `&Path`; the shell calls `as_ref()`.

4. `impl Mul<V2> for f64` implements a trait we do not own for a type we do not
   own. Explain in two or three sentences why Rust accepts it, and what could go
   wrong if Rust accepted `impl Mul<f64> for f64` from your crate.
   *Hint:* who else could write the second impl, and what would happen if two
   crates did?

5. Give `TextIndex` in `code/examples/ch02_index.rs` an
   `#[diagnostic::on_unimplemented]` attribute, then try `&text[1.5]`. Predict
   which parts of the diagnostic change. Does the message appear even though the
   call is an index expression, not a call to a function with a `TextIndex`
   bound?
   *Hint:* the bound is reached through `impl<I: TextIndex> Index<I> for Text`;
   look for the note "required for `Text` to implement ...".
