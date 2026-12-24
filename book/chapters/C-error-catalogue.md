# Appendix C · Error Catalogue

This appendix lists every diagnostic that appears in the book: errors with a
code, errors without one, lints, and the `compile_error!` messages of the book's
own macros. For each one it gives what the diagnostic usually means in code that
overloads through traits, the typical fixes, and where the book explains it,
with the programs that reproduce it. Every program named here is in
`code/compile_fail/`, and its `.stderr` snapshot shows the full diagnostic as
rustc 1.101.0 prints it; `python3 tools/run_examples.py --only <name> --show`
prints it again.

Three habits make these diagnostics easier to read:

- **Find the obligation.** "the trait bound `X: Trait` is not satisfied" names
  the one requirement that failed. Everything else ("required for ... to
  implement ...", "required by a bound in ...") is the path from your code to
  that requirement. Read it bottom-up when the top is too general (Chapters 7,
  16).
- **Ask which impl you expected.** "the following other types implement trait"
  lists candidates the compiler considered; if the impl you meant is missing,
  one of its bounds failed. Frameworks hide some candidates on purpose with
  `#[diagnostic::do_not_recommend]` (Chapters 8, 18).
- **Check one argument at a time.** For a function that "is not a handler", the
  compiler cannot say which argument is wrong. Assertion helpers can
  (Chapters 14, 18).

`rustc --explain E0277` prints the long explanation of any code.

## Errors with a code

### E0034 — multiple applicable items in scope

**Means:** a method call matches methods of two traits at the same step of
method lookup, and nothing decides between them. Name the trait with fully
qualified syntax, `Trait::method(&value)`. In autoref specialization it means
two tiers sit at the same number of references (Chapter 4). (Chapters 1, 4;
`ch01_ambiguous_method`, `ch04_ambiguous_tiers`)

### E0046 — not all trait items implemented

**Means:** an impl lacks a required item. When the item is hidden and its type
cannot be named, the trait is sealed: use it, and do not implement it. (Chapter
22; `ch22_sealed`)

### E0061 — this function takes N arguments but M arguments were supplied

**Means:** Rust has no arity overloading, so a call with a different number of
arguments is simply wrong. When the function takes a tuple, the fix is often a
pair of parentheses rather than what the compiler suggests. The same happens
with overload sets from crates that take the arguments as a tuple. (Chapters 3,
19; `ch03_two_arguments`, `ch19_function_group_no_tuple`)

### E0117 — only traits defined in the current crate can be implemented for arbitrary types

**Means:** an orphan-rule violation: both the trait and the type (here, every
type in the impl header that could make it local) belong to other crates. A
tuple of local types is not local. This is why an overload set keyed on a tuple
of argument types is closed to other crates. Use a local newtype, or a trait
keyed on one type at a time. (Chapters 6, 12, 19; `ch06_orphan`,
`ch12_closed_to_other_crates`, `ch19_foreign_tuple`)

### E0119 — conflicting implementations of trait

**Means:** two impls of the same trait could apply to the same type. Coherence
compares the impl *heads*; bounds help only when the compiler may reason that a
type does not implement a trait, which it may not for a foreign trait that its
crate could implement later ("upstream crates may add a new impl"). The cures
used in this book:

- add a tag parameter whose values differ between the impls, so the heads cannot
  unify (Chapters 6, 7; `ch06_overlap_without_tag`, `ch07_step3_overlap`,
  `ch06_ex2_same_tag`, `ch20_pluck_overlap`,
  `ch21_ex5_no_fallible_flag`);
- keep the trait whose absence you rely on local, so negative reasoning is
  allowed (Chapters 2, 6, 10; `ch02_upstream_may_add`, `ch06_upstream_may_add`,
  `ch10_bundle_overlap`);
- add a marker parameter to the trait, as axum's `FromRequest<S, M>` does
  (Chapter 8; `ch08_no_marker_overlap`);
- give up the overlapping impl: plain generics cannot choose by bounds
  (Chapter 4; `ch04_overlapping_bounds`, `ch04_ex4_report_is_error`);
- in an overload set, give the clauses different argument types (Chapter 22;
  `ch22_conflicting_clauses`, `ch22_ex4_conflict`).

A new blanket impl in a library causes this error in programs that compiled before.
(Chapter 24; `ch24_semver_new_impl`)

Overlapping clauses of `#[overloads]` report it too, at the attribute (Chapter
12; `ch12_overlapping_generic_clause`, `ch12_upstream_generic_clause`).

### E0201 — duplicate definitions with name ...

**Means:** a trait impl defines the same item twice. Rust has one item per name;
for inherent methods the same mistake is E0592. (Chapter 1;
`ch01_duplicate_in_impl`)

### E0207 — the type parameter is not constrained by the impl trait, self type, or predicates

**Means:** an impl declares a type parameter that the trait and the self type do
not determine. A bound such as `F: Fn(A)` does not count, because a type may
implement `Fn` for several argument types. This is the error that forces the tag
parameter to exist: move the parameter into the trait, `Handler<(A,)>`.
(Chapters 6, 7; `ch06_unconstrained`, `ch06_arity_tag_unconstrained`,
`ch07_step2_unconstrained`)

### E0210 — type parameter must be used as an argument to some local type

**Means:** an orphan-rule violation for a generic impl: `impl<T> ForeignTrait for
T` (or with `T` before any local type in the header) would cover types other
crates own. A library's handler shapes are closed this way; wrap the shape in a
local type. (Chapters 6, 16; `ch06_orphan_generic`, `ch16_new_handler_shape`)

### E0252 — the name is defined multiple times

**Means:** two imports bring the same name into one scope. Rename one with
`as`. (Chapter 1; `ch01_ex1_two_imports`)

### E0275 — overflow evaluating the requirement

**Means:** proving a bound needed more nested steps than the recursion limit
allows. Curried handlers add a level per argument; raise the limit with
`#![recursion_limit = "N"]` or use fewer levels. (Chapter 15;
`ch15_recursion_limit`, `ch15_too_many_curried`)

### E0277 — the trait bound is not satisfied

**Means:** a required impl does not exist. It is the most common error in this
book, and its meaning depends on which bound failed:

- **A type with no impl of an overloading trait.** Add the impl, or convert the
  argument. A custom `#[diagnostic::on_unimplemented]` message can say what is
  accepted. (Chapters 1–3, 12, 19; `ch01_integer_area`, `ch02_no_impl`,
  `ch02_custom_message`, `ch02_ex1_string_ref`, `ch02_ex5_index_message`,
  `ch03_ex3_two_integer_impls`, `ch12_no_matching_clause`,
  `ch19_function_group_no_clause`, `ch19_ex1_one_tuple`,
  `ch12_literal_fallback`, `ch12_ex1_two_unsigned`, `ch12_ex3_map_set`; the
  path from the call to the missing impl, read as a failed proof, in Chapter 16,
  `ch16_failed_proof`)
- **A function that is not a handler or a system.** One argument is not an
  extractor or system parameter, the result is not convertible, a body extractor
  is not last, there are more arguments than the arity cap, or a sync function is
  used where an async one is expected. Check each argument separately.
  (Chapters 7–11, 14, 15, 17, 18; `ch07_not_an_extractor`,
  `ch07_too_many_arguments`, `ch08_body_not_last`, `ch08_not_an_extractor`,
  `ch08_too_many_arguments`, `ch09_sync_fn_handler`, `ch11_not_a_system`,
  `ch11_ex2_thirteen`, `ch14_not_an_extractor`, `ch14_wrong_output`,
  `ch15_curried_not_an_extractor`, `ch17_two_bodies`, `ch18_which_argument`,
  `ch18_many_arities`, `ch18_one_candidate`, `ch18_seventeen_arguments`,
  `ch18_on_unimplemented`, `ch18_with_do_not_recommend`,
  `ch18_ex1_find_argument`, `ch18_ex3_extract_message`)
- **`... cannot be extracted from ...`.** The crate of Part VII names the wrong
  argument itself, because it asks for the arguments first and for extractors
  second. (Chapter 22; `ch22_wrong_argument`, `ch22_wrong_result`,
  `ch22_too_many_arguments`, `ch22_no_clause`, `ch22_ex2_borrowed_argument`;
  compare `ch22_lab_wrong_argument` and `ch22_two_frameworks`)
- **An assertion helper pinpointing the cause.** The same error, reported for
  one part of the handler at a time: an argument, the result, the captures.
  (Chapters 14, 18; `ch14_assert_pinpoints`, `ch14_ex5_check_output`,
  `ch18_assert_pinpoints`, `ch18_debug_handler_catches`,
  `ch18_non_clone_pinpoint`)
- **A function that another library does not accept.** The same error from the
  real axum, Bevy and wasmtime. (Chapter 21; `ch21_axum_body_not_last`,
  `ch21_bevy_not_a_system`, `ch21_wasmtime_string`)
- **`HNil: Plucker<X, _>`.** A search through a heterogeneous list reached the
  end: there is no `X` in the list. (Chapter 20; `ch20_frunk_missing`,
  `ch20_static_injection_missing`)
- **`the member ... was not set`.** A builder generated by bon was finished
  without a required argument. (Chapter 19; `ch19_bon_missing`)
- **A handler that is not `Clone`.** It captured a non-`Clone` value; share it
  with `Arc`. (Chapters 5, 7, 8, 18; `ch05_closure_not_clone`, `ch07_not_clone`,
  `ch08_not_clone`, `ch18_non_clone_capture`)
- **Something that is not `Send`.** A captured or stored value (an `Rc`, a
  `PhantomData<T>` of a non-`Send` tag) or a future that holds one across an
  `.await`. (Chapters 5, 6, 9, 23; `ch05_closure_not_send`,
  `ch06_phantom_not_send`, `ch09_rc_across_await`, `ch23_ex3_not_send`)
- **Something in a `static` that is not `Sync`.** A trait object has forgotten
  whether it is: write `dyn Trait + Sync`. (Chapter 23; `ch23_table_without_sync`)
- **An extractor that did not opt in, or a state that cannot be extracted.**
  `Option<T>` needs `OptionalFromRequestParts`; `State<T>` needs
  `T: FromRef<S>`. (Chapter 8; `ch08_option_not_opted_in`,
  `ch08_state_without_from_ref`)
- **A type that is not a component or query data.** (Chapter 10;
  `ch10_not_a_component`, `ch10_not_query_data`)
- **A trait that stops at an arity cap.** std's tuple impls stop at 12 elements;
  `extractor_framework!` and HList conversions stop where their macros stop.
  (Chapters 13, 15; `ch13_thirteen_tuple`, `ch15_thirteen_arguments`,
  `ch15_combine_past_the_cap`)
- **Other cases**: the autoref probe committing to the first tier for a local
  closure (Chapter 5; `ch05_probe_closure`), a method on an `async fn` trait
  whose future is not `Send` (Chapter 9; `ch09_async_fn_in_trait`), a handler
  parameter that is a borrow (`&Method`) where an owned extractor is required
  (Chapter 18; `ch18_borrowed_param`).

### E0282 — type annotations needed

**Means:** a type is unknown and nothing in the program could determine it: a
closure with no bound to take its signature from, the element type of a `Vec`
that nothing fills. Annotate it. (Chapters 2, 3, 5; `ch02_closure_needs_type`,
`ch03_cannot_infer`, `ch05_closure_needs_annotation`)

### E0283 — type annotations needed (cannot satisfy ...)

**Means:** a type is unknown and *several* impls could provide it, so inference
by unique candidate fails. Annotate the type or use a turbofish. In frameworks:
an argument type implements two extractor traits, a closure's parameter types
are not written, a second impl was added somewhere that makes an old call
ambiguous, or Bevy's inference bound is missing. (Chapters 3, 6, 8, 11, 12, 16,
18; `ch03_ambiguous_collect`, `ch03_ex1_sum_unknown`, `ch03_ex4_two_candidates`,
`ch06_ambiguous_tag`, `ch08_ambiguous_marker`, `ch11_only_semantic_bound`,
`ch12_ambiguous_argument`, `ch16_two_candidates`,
`ch16_unique_candidate_after`, `ch18_ambiguous_extractor`,
`ch18_closure_needs_types`)

### E0284 — type annotations needed (cannot satisfy `<_ as Trait>::Output == ...`)

**Means:** the unknown type is constrained only through an associated type, for
example the error type of `str::parse` when the result type is unknown, or the
rest of a list when two elements have the type you ask for. (Chapters 3, 20;
`ch03_parse_unknown`, `ch20_frunk_duplicate`)

### E0308 — mismatched types

**Means:** two types that must be equal are not. In this book: two different
function items (each has its own type) in one variable; boxed callbacks with
different signatures in one `Vec`; a capturing closure where a function pointer
is required; the state type inferred from one place and given another at
`with_state`; the item of a Bevy parameter passed where the declared parameter
type is expected (Bevy's semantic bound is missing); a `let` that tries to reuse
the name of an overload set, which is a unit struct or a constant and cannot be
shadowed by a binding; a library whose feature changes a type. (Chapters 5, 8, 11,
12, 22, 23; `ch22_name_is_a_constant`, `ch23_feature_changes_a_type`,
`ch05_two_fn_items`, `ch05_mixed_signatures`, `ch05_capturing_to_fn_pointer`,
`ch08_state_inferred`, `ch11_only_inference_bound`, `ch12_shadowed_set`)

### E0310 — the parameter type may not live long enough

**Means:** a type parameter must be `'static` because a value whose type
mentions it is boxed as a `'static` trait object. Erasing a handler together
with a `PhantomData` of its tag is the case here; add `T: 'static`, as axum's
routing functions do. (Chapter 7; `ch07_ex6_stored_tag`)

### E0373 — closure may outlive the current function, but it borrows ...

**Means:** a closure that is returned (here, the inner level of a curried
handler) borrows a local. Add `move`. (Chapter 15; `ch15_missing_move`)

### E0382 — use of moved value

**Means:** an `FnOnce` closure (or a value moved into a call) was used twice.
(Chapter 5; `ch05_ex5_call_once_twice`)

### E0392 — type parameter is never used

**Means:** a struct declares a parameter, typically a tag, that no field
mentions. Add a `PhantomData` field, usually `PhantomData<fn() -> T>`.
(Chapter 6; `ch06_unused_param`)

### E0403 — the name is already used for a generic parameter

**Means:** a macro generated the same generic parameter name twice, here because
the list of names passed to it repeated one. (Chapter 13;
`ch13_ex1_repeated_name`)

### E0425 — cannot find type ... in this scope

**Means:** a name is not defined where it is used. In this book it is a
placeholder of a macro that the macro did not replace, because it stood in a
position the macro does not look at, or a type such as `Vec` that the prelude of a
`no_std` crate does not have. (Chapters 20, 23; `ch20_impl_for_tuples_handler`,
`ch23_vec_in_no_std`)

### E0428 — the name is defined multiple times

**Means:** two items with the same name in one namespace of one module: two
functions called `area`. Rust has one item per name. (Chapter 1;
`ch01_duplicate_fn`)

### E0432, E0433 — unresolved import, cannot find a module or crate

**Means:** a path leads nowhere. In Part VII, something exists only under a
condition: `std` in a `no_std` crate, an item behind a Cargo feature, `Arc` on a
processor without atomics. The note "found an item that was configured out" shows
the condition. (Chapter 23; `ch23_std_in_no_std`, `ch23_boxed_without_alloc`,
`ch23_arc_without_atomics`)

### E0463 — can't find crate for `std`

**Means:** the target has no standard library (or `rustup` has not installed it).
Add `#![no_std]`, or `rustup target add`. (Chapter 23; `ch23_std_on_bare_metal`)

### E0525 — expected a closure that implements the `Fn` trait, but this closure only implements `FnMut` (or `FnOnce`)

**Means:** the closure's captures decide which `Fn` traits it implements, and
the bound asked for more. A closure that gives away a captured value is only
`FnOnce`; frameworks take `FnOnce + Clone` and clone before each call. The crate of
Part VII takes `Fn`: put what changes into the context. (Chapters 5, 7, 22;
`ch05_fnmut_not_fn`, `ch07_step6_fn_once`, `ch22_changes_a_capture`)

### E0539 — malformed `cfg` attribute input

**Means:** a condition has a form that does not exist, such as `feature("std")` instead
of `feature = "std"`. (Chapter 22; `ch22_invalid_condition`)

### E0592 — duplicate definitions with name ...

**Means:** two inherent methods with the same name for one type, in one impl
block or in two. Rust has no method overloading; `#[overloads]` (Chapter 12)
turns such pairs into one generic method. (Chapter 1; `ch01_duplicate_methods`,
`ch01_duplicate_in_one_block`)

### E0593 — function is expected to take N arguments, but it takes M

**Means:** a closure was passed where a different arity is required. The `Fn`
bound fixes the arity. (Chapter 5; `ch05_ex2_wrong_arity`)

### E0597 — borrowed value does not live long enough

**Means:** a handler captured a reference to a local, but handlers are stored as
`'static` trait objects. Move an owned value (or an `Arc`) into the closure.
(Chapter 18; `ch18_captured_local_borrow`)

### E0599 — no method named ... found

**Means:** the method exists in a trait that is not in scope. For autoref
specialization, the macro must bring every tier trait into scope. (Chapter 4;
`ch04_tiers_not_in_scope`)

### E0603 — the module is private

**Means:** a path goes through something that is not `pub`. Here it is the lock of a
sealed trait. (Chapter 22; `ch22_sealed_by_name`)

### E0618 — expected function, found `&mut Func`

**Means:** a value whose type is a generic parameter is called directly while
the callable bounds are written on another type (`for<'a> &'a mut Func`). Bevy's
`call_inner` helper exists to avoid it. (Chapter 11; `ch11_direct_call`,
`ch11_ex3_one_bound_direct_call`)

### E0658 — use of an unstable feature

**Means:** the code uses a feature that is not stable in Rust 1.101. In this book:
the parenthesized `Fn<(A, B)>` spelling of the `Fn` traits, and `impl Trait` in
an associated type (which is why handlers box their futures). With E0183, manual
impls of the `Fn` traits. (Chapters 5, 9, 23; `ch05_parenthesized_sugar`,
`ch09_impl_trait_in_assoc_type`, `ch23_fn_impl_on_stable`)

### E0790 — cannot call associated function on trait without specifying the corresponding `impl` type

**Means:** a trait's associated function, such as `Default::default()`, is
called where nothing tells the compiler which type's impl to use. Annotate the
type, or call it on the type: `u32::default()`. (Chapter 3;
`ch03_default_unknown`)

## Errors without a code, and lints

### future cannot be sent between threads safely

**Means:** an async handler's future holds a non-`Send` value (an `Rc`, a
`RefCell` guard, a `MutexGuard` of std's mutex) across an `.await`, and the
framework requires `Send` futures. End the value's scope before the `.await`, or
use a `Send` type. (Chapter 9; `ch09_future_not_send`,
`ch09_ex2_guard_across_await`)

### incompatible lifetime on type

**Means:** a struct's bound requires `'static` from a type that contains an
elided lifetime of a function signature. It is why the `'static` bound of Bevy's
queries sits on the `SystemParam` impl, not on `QueryData`. (Chapter 10;
`ch10_static_on_trait`)

### lifetime may not live long enough

**Means:** a value's type cannot be converted to a type with a shorter lifetime,
here because a `PhantomData<fn(T)>` marker makes the struct contravariant.
(Chapter 6; `ch06_ex4_contravariant`)

### missing lifetime in associated type

**Means:** an associated type, such as the `Output` that `#[overloads]`
generates, would need a lifetime borrowed from `self`, and associated types have
no elided lifetimes. A method that returns a borrow cannot be an overloaded
clause. (Chapter 12; `ch12_borrowed_output`)

### a method with this name may be added to the standard library in the future (`unstable_name_collisions`)

**Means:** a trait method named `call` on a function item collides with the
unstable `Fn::call`. It is a warning; call it as `Handler::call(f, ...)` or pick
another name. (Chapter 7; `ch07_call_name_collision`)

### use of `async fn` in public traits is discouraged (`async_fn_in_trait`)

**Means:** a public trait's `async fn` gives callers no way to require that its
future is `Send`. Declare the method as `fn ... -> impl Future<Output = ..> +
Send`, as axum-core does. (Chapter 9; `ch09_async_fn_in_trait_lint`)

### unexpected `cfg` condition name (`unexpected_cfgs`)

**Means:** a `#[cfg(..)]` or `#[cfg_attr(..)]` asks for a name that neither the compiler
nor `Cargo.toml` knows, usually because it is misspelled. It is a warning, and the
condition does not hold. Correct the name, or declare it under `[lints.rust]`.
(Chapter 22; `ch22_misspelled_condition`)

### `$x:pat_param` is followed by `:`, which is not allowed for `pat_param` fragments

**Means:** a `macro_rules!` pattern puts a `:` after a pattern fragment, which
the follow-set rules forbid. Match the argument as token trees instead.
(Chapter 18; `ch18_pat_param_colon`)

### custom attribute panicked

**Means:** a procedural macro reported its error by panicking; the text is in the
`help`. With overfn, it says that two overloads have the same number of arguments.
(Chapter 19; `ch19_overfn_same_arity`)

### Messages of the book's macros

- **`all overloads of ... must have the same receiver`**, from `#[overloads]`:
  clauses of one overloaded method mix `&self`, `&mut self`, `self` or no
  receiver. The attribute of `tupled` says "all clauses of". (Chapter 12;
  `ch12_mixed_receivers`)
- **`all clauses of ... must have the same visibility`**, from the `#[overloads]` of
  `tupled`: one clause is `pub` and another is not, and the generated method can
  only have one visibility. Give the private function a name of its own.
  (Chapter 22)
- **`an overloaded method cannot return a borrow without a named lifetime`**, from
  the `#[overloads]` of `tupled`: name the lifetime of the argument, or return an
  owned value. (Chapter 22; `ch22_borrowed_output`)
- **`MIN must not be greater than MAX`**, from `all_tuples!`: the arity range is
  empty. (Chapter 13; `ch13_bad_macro_input`)

## Panics at initialization

Two conflicts are found by `mini-bevy` when a system is initialized, not by the
compiler, because they depend on the combination of parameters:

- **`system \`...\`: ResMut<T> conflicts with Res<T> in the same system`** — one
  system asks for a resource both mutably and immutably. Bevy reports the same
  conflict as error B0002.
- **`... &mut T conflicts with &T in the same system`** — two queries (or one
  tuple) of one system ask for a component both mutably and immutably. Bevy
  reports it as error B0001.

(Chapter 10; `code/examples/ch10_access_conflicts.rs`)
