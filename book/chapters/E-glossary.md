# Appendix E · Glossary

Terms are listed alphabetically, with the chapter that explains them.

**access set** — the resources and components a Bevy system reads and writes,
recorded by its parameters when the system is initialized, before it runs. Two
systems whose access sets are compatible (neither writes what the other touches)
may run in parallel. Chapters 10, 11, 17.

**ad hoc polymorphism** — one name with different code for different types,
chosen from the types at the use site. Overloading and traits are both ad hoc.
Contrast with *parametric polymorphism*. Chapter 1.

**affine** — usable at most once. A request body is an affine resource: an
extractor that consumes it must come last. Chapter 17.

**arity** — the number of arguments of a function. The **arity cap** is the
largest arity a library supports with its per-arity impls (16 in axum, Actix
Web and Bevy's function systems). Chapters 7, 13, 15.

**autoref specialization** — choosing an implementation by the traits a type
implements, on stable Rust, by giving each choice an impl for a different
number of references and letting method lookup try them in order. Works only in
macros, on concrete types. **Autoderef specialization** (Chapter 4's *autoderef
tower*) is the variant whose methods take `self` by value, so that each
dereference tries exactly one tier, in strict order. Chapter 4.

**bare metal** — a program that runs without an operating system, and so without
`std`. Chapter 23.

**blanket impl** — an impl for every type that satisfies a bound, such as
`impl<F: Fn(u8)> Handler for F`. Chapters 2, 6.

**bundle** — what Bevy's `spawn` accepts: one component, or a tuple of bundles.
Chapter 10.

**coherence** — the rule that, for any trait and type, at most one impl
applies. It is checked by the **overlap check** (two impls whose heads could
apply to the same type are rejected, E0119) and made possible across crates by
the **orphan rules**. Chapter 6.

**context** — what a framework extracts handler arguments from: a request, a
world, a command line, a job. Chapter 7.

**currying** — turning a function of several arguments into a chain of
functions of one argument each. Recursion on curried functions removes the
arity cap. Chapter 15.

**dev-dependency** — a dependency for tests and examples only. Chapter 24.

**dictionary passing** — the translation of trait-constrained code into code
that takes an explicit table of functions (the dictionary). Monomorphization
makes the dictionary disappear; `dyn` brings one back as a vtable. Chapter 16.

**double bound** — Bevy's pair of higher-ranked bounds on a system function:
one mentions the parameter types, so that they can be inferred; the other
mentions the items of a particular run, so that the function can be called with
them. Chapter 11.

**erasure** — forgetting a value's type (and its tag) behind a function pointer
or a trait object, so that values of different types can be stored together.
Chapters 5, 7, 8, 11.

**exclusive system** — a Bevy system that takes `&mut World` and so conflicts
with every other system. Chapter 11.

**expected type** — the type the context of an expression requires (from an
annotation, a parameter, a return position). Inference uses it to choose an impl
when the arguments do not. Chapter 3.

**extractor** — a type that can be built from the context; axum's word. A
handler's arguments must all be extractors. Bevy's equivalent is the *system
parameter*. Chapters 7, 8.

**feature (Cargo)** — a named option of a crate that adds code. Cargo builds a crate
once per program, with all features that anyone asked for. Chapter 23.

**`Fn` traits** — `Fn`, `FnMut` and `FnOnce`, implemented by closures, function
items and function pointers. `Fn(A, B) -> R` is sugar for
`Fn<(A, B), Output = R>`: the arguments form one tuple. Chapter 5.

**function item** — the value a function's name denotes. Each function item has
its own zero-sized type, which can be coerced to a **function pointer** type
such as `fn(u8) -> u8`. Chapters 1, 5.

**`#[fundamental]`** — an internal attribute on a few types (`&T`, `&mut T`,
`Box<T>`, `Pin<P>`) and traits (among them the `Fn` traits and `Sized`) that
changes the orphan and overlap rules: for a fundamental trait, the compiler may
assume that a type does not implement it unless an impl says so. Chapters 2, 6.

**generic associated type (GAT)** — an associated type with its own generic
parameters, such as Bevy's `type Item<'w, 's>`. Chapter 10.

**handler** — a function or closure accepted through the tuple-dispatch
pattern; Bevy calls it a *system*. Chapters 7, 8.

**higher-ranked trait bound** — a bound that must hold for every lifetime, such
as `for<'a> &'a mut F: FnMut(Res<'a, T>)`. Chapters 5, 11.

**HList** — a heterogeneous list built from nested pairs (`HCons<A, HCons<B,
HNil>>`), which can be appended and taken apart at the type level, without an
arity cap. warp uses one to combine filters. Chapter 15.

**independence** — the relation between two systems that may run in either
order, or at the same time, with the same result: their access sets do not
conflict. Chapter 17.

**index tag** — a tag that records a position in a heterogeneous list, such as
frunk's `There<There<Here>>`. It keeps the impls for "the head" and "in the tail"
apart, and the compiler infers it. Chapter 20.

**inference by unique candidate** — the solver infers a type parameter (such as
a tag) because exactly one impl can apply; if a second impl becomes applicable,
the same call fails with E0283. Chapters 6, 16.

**marker type** — a type that exists only to be part of a tag: `ViaParts`,
`IsFunctionSystem`, `HasSystemInput`. Often an empty enum or a unit struct.
Chapters 6, 8, 11.

**method lookup** — the order in which the compiler tries receiver types for a
method call: the receiver by value, then `&`, then `&mut`, then one dereference
and the same again. Chapter 4.

**minimum supported Rust version (MSRV)** — the oldest compiler that a crate
promises to work with, `rust-version` in its manifest. Chapter 23.

**monomorphization** — compiling a separate copy of generic code for every set
of type arguments it is used with. It is why trait-based overloading costs
nothing at run time. Chapters 1, 2, 16.

**negative reasoning** — the compiler's conclusion that a type does *not*
implement a trait, used to accept impls that would otherwise overlap. It is
allowed only when no other crate could add the impl (a local trait for a type
others cannot implement it for, or a `#[fundamental]` trait). Chapter 6.

**`no_std`** — the attribute `#![no_std]`: a crate that links `core`, and perhaps
`alloc`, and not `std`. It can be used in every program. Chapter 23.

**orphan rules** — the rules that decide which crate may write an impl: roughly,
the trait or the type must be local to the crate. Chapter 6.

**overload set** — the meanings of one overloaded name: the impls of a trait,
or the clauses of an `overload!` set. Chapters 1, 12.

**overloading** — one name, several meanings, chosen from the static types at
the use site. Rust has no overloaded names; it overloads through traits.
Chapter 1.

**parametric polymorphism** — the same code for every type, as in a generic
function that only moves values around. Chapter 1.

**`PhantomData`** — a zero-sized field that makes a struct behave as if it
contained a value of a type, used to mention a type parameter that no field
uses. `PhantomData<fn() -> T>` is the usual choice for tags. Chapter 6.

**proof term** — in Part V, the reading of a tag as the record of how the
compiler proved that a function implements the handler trait. Chapter 16.

**query** — a Bevy system parameter that iterates over the entities with some
components; what it asks for is described by a `QueryData` type such as
`(&Position, &mut Velocity)`. Chapter 10.

**rejection** — what an extractor returns when it fails; it converts into the
response and the handler does not run. Chapter 8.

**run condition** — a system that returns `bool`, deciding whether other systems
run. Chapter 11.

**schedule** — an ordered collection of systems. `mini-bevy` groups systems with
compatible access sets into batches that could run in parallel; Bevy's executor
makes that decision as it runs, from the same access sets. Chapters 11, 17.

**sealed trait** — a public trait that only its own crate can implement. Others can
use it in bounds and call it. Chapter 22.

**semantic versioning** — the convention that a version number says whether an
update may break its users. Cargo relies on it. Chapter 24.

**system, system parameter** — Bevy's names for a handler and an extractor. A
system parameter has persistent state, registers its accesses when the system
is initialized, and produces its value at each run. Chapters 10, 11.

**tag (tag parameter)** — a trait type parameter that appears in no method
signature, is inferred from the implementing type, and keeps blanket impls
apart: `T` in axum's `Handler<T, S>`, `Marker` in Bevy's traits. Chapters 6, 7.

**trusted publishing** — publishing to crates.io from a CI workflow that proves its
identity, with a short-lived token instead of a stored one. Chapter 24.

**the tuple-dispatch pattern** — a context, an extractor trait, a handler trait
with a tag, one blanket impl per arity, and erasure: the mechanism behind axum,
Actix Web and Bevy. Chapter 7.

**turbofish** — the `::<T>` syntax that gives a generic function its type
arguments explicitly: `"42".parse::<u8>()`. Chapter 3.

**typestate** — recording in a value's type which operations were already done, so
that a wrong order does not compile. bon's builders use it to require arguments.
Chapter 19.

**variadic generics** — generics over a list of types of any length. Rust does
not have them; libraries approximate them with one impl per arity, generated by
macros. Chapters 13, 18.

**`ViaParts`, `ViaRequest`** — axum's marker types for the two families of
`FromRequest` impls: extractors that need only the request's parts, and
extractors that consume the body. Chapter 8.
