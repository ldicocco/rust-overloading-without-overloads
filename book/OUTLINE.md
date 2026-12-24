# Overloading Without Overloads — Book Outline

**Full title:** *Overloading Without Overloads — How Axum and Bevy Accept Any
Function: Traits, Tuples, Tags and Ad Hoc Polymorphism in Rust*

**Reader.** A programmer who writes Rust (ownership and borrowing, structs and
enums, traits and generics, closures, iterators, `Result`, Cargo) and has used,
or at least seen, a framework that "accepts any function": axum's
`get(handler)`, Bevy's `add_systems((a, b, c))`. They have wondered how a
language without function overloading does that, or have met an error such as
"the trait bound `fn(String, Method) {handler}: Handler<_, _>` is not satisfied"
and could not read it. They are **not** type theorists or compiler experts:
coherence, higher-ranked bounds, generic associated types and trait solving are
explained from the beginning, with programs, when they first appear.

**A teaching book.** The book builds every mechanism before it names it. Each
chapter starts from a concrete program the reader would want to write, grows it
in small verified steps, reads every diagnostic with the reader, and only then
states the general rule. The theory (Part V) comes after the reader has built
and used the machinery, and is told through programs too. See `tools/AUTHORING.md`,
section 1, for what this means for every chapter.

**Versions.** Rust 1.101.0, edition 2024, standard library only, except Part VI,
whose crates are pinned in `code/ecosystem/Cargo.toml`. The crate of Part VII
supports Rust 1.94 (Rust 1.101, released on 2026-12-24, was examined and has
nothing that it needs). The real
libraries discussed were read at their latest versions (checked 2026-12-24):
axum 0.8.9 and axum-core 0.5.6, bevy 0.20.1 (bevy_ecs 0.20.1), actix-web
4.24.2, warp 0.4.4, anyhow 1.0.105, clap_builder 4.6.10, variadics_please 2.0.0,
serde 1.0.230, sqlx-core 0.9.1, tower-service 0.3.3. Nightly-only features are
described as such, with the date of the nightly that was checked
(1.103.0-nightly, 2026-12-22).

**Origin.** The book grew out of a 28-page paper, *Overloading Without
Overloads* (rustc 1.75, edition 2021, axum 0.7.9, Bevy 0.14–0.17), kept in
`reference/` with its code. Its miniatures became the libraries in
`code/crates/`; its sections became Parts II–V, rewritten for teaching; Part I,
the queries and bundles of Chapter 10, the async and Actix material of
Chapter 9, the `#[overloads]` attribute, the HList material and every exercise
are new.

**Method.** Every statement about what the compiler accepts or rejects is backed
by a program: an example that compiles (its output is shown) or a program that is
rejected (its diagnostics are shown, captured from rustc 1.101.0). Every statement
about a real library names the version and the file it was checked in.

## The code

```text
code/crates/mini-axum        axum's handler machinery: Handler<T, S>, the two
                             extractor traits with ViaParts/ViaRequest,
                             IntoResponse, State/FromRef, OptionalFromRequestParts,
                             Router with two-step erasure (MakeErasedHandler,
                             with_state), HandlerService, block_on. Async, like axum.
code/crates/mini-bevy        Bevy's ECS: World, Component, Bundle, Access,
                             SystemParam (State, Item<'w, 's>, init_state,
                             init_access, get_param), Res/ResMut/Local, Query and
                             QueryData, SystemParamFunction with the fn marker and
                             the double higher-ranked bound, In/HasSystemInput,
                             IntoSystem with IsFunctionSystem /
                             IsExclusiveFunctionSystem / () (the exclusive
                             tag follows Bevy 0.14-0.19; 0.20 made &mut World
                             a system parameter), pipe,
                             IntoScheduleConfigs with ScheduleConfigTupleMarker,
                             run_if, Schedule (batches, conflicts), App.
code/crates/overload-lab     Overload<Args>, overload!, ov!, extractor_framework!;
                             re-exports the macros below.
code/crates/overload-macros  all_tuples!, all_tuples_split!, #[overloads]
                             (procedural macros with no dependencies).
code/ecosystem               a second workspace, with crates.io dependencies:
                             the examples of Part VI and a small library with
                             an open overload set.
code/tupled                  a third workspace: the crate that Part VII prepares
                             for crates.io, with its macro crate tupled-macros, a
                             bare-metal user and check.sh. Not frozen, but quoted:
                             run the harness for ch22-ch24 after a change.
```

The libraries are **frozen** for chapter authors (see `tools/AUTHORING.md`):
chapters include excerpts of them through the `ANCHOR` regions that already
exist, and build anything else they need in their own example files.

## Threads that run through the book

- *One name, one item; one trait, many impls.* Rust moves overloading from
  names to traits. Every technique in the book is a trait with several impls
  and a way of letting the compiler pick one (Ch. 1–4, 12).
- *The compiler can see a function's parameter types.* A bound
  `F: Fn(A, B) -> R` lets inference read `A`, `B` and `R` off any function.
  This is what lets a framework "accept any function whose arguments it can
  supply" (Ch. 5, 7).
- *The tag is the proof.* The trait parameter that keeps blanket impls apart is
  inferred from the function's signature and records which impl was used and
  how. Several chapters print it with `std::any::type_name` (Ch. 6, 7, 11, 15,
  16).
- *Erase late.* Keep the types while the information in them is needed, then
  forget them behind a function pointer or a trait object (Ch. 5, 7, 8, 11).
- *Open, but fragile.* Anyone can add an extractor or a system parameter with
  one impl; the price is coherence rules, inference that depends on a unique
  candidate, and diagnostics that need help (Ch. 6, 16, 18).

## Running examples

- **A notes service** on `mini-axum` (Ch. 1, 8, 9, 18): `GET /notes`,
  `GET /notes/{id}`, `POST /notes`, state in an `Arc<Mutex<..>>`, custom
  extractors (a user agent, an API key), rejections.
- **A small simulation** on `mini-bevy` (Ch. 1, 10, 11, 17): entities with
  `Position` and `Velocity`, resources `Time`, `Score` and a `Log`, systems
  that move, count and report.
- **Services by type** (`Config`, `Pool`, `Clock`) for Chapters 20 and 21.
- **Text and geometry** for Part I and Chapters 12 and 19: finding patterns in strings,
  `area` and `scale` of shapes, connecting to a host with optional arguments.
- **A chat bot** that Chapter 7 builds from scratch: a `Message` context,
  extractors `User`, `Text`, `Arg<T>`, handlers registered by command.
- **A CLI dispatcher, a job queue, an event bus and a small dependency
  injection container** for Chapter 14.

- **The crate `tupled`** (Ch. 22–24): a chat bot with a map of handlers, a device
  with a `static` command table, shapes with overloaded functions and methods.

## Terminology (use these words, consistently)

| Term | Meaning |
|---|---|
| overloading | one name, several meanings, chosen from the static types at the use site |
| ad hoc / parametric polymorphism | different code per type / the same code for all types |
| overload set | the meanings of one overloaded name (a trait's impls, `overload!` clauses) |
| blanket impl | an impl for every type satisfying a bound: `impl<F: Fn(u8)> Tr for F` |
| coherence, overlap check, orphan rules | at most one impl applies; who may write which impl |
| tag (tag parameter) | a trait type parameter that appears in no method signature, is inferred, and keeps blanket impls apart (`T` in `Handler<T, S>`, `Marker` in Bevy) |
| marker type | a type that exists only to be (part of) a tag: `ViaParts`, `IsFunctionSystem`, `HasSystemInput` |
| context | what arguments are extracted from: a request, a world, a command line |
| extractor | a type that can be built from the context (axum's word; Bevy's is *system parameter*) |
| handler | a function or closure accepted through the pattern (Bevy's word: *system*) |
| erasure | forgetting a type (and its tag) behind a function pointer or trait object |
| arity, arity cap | the number of arguments; the largest arity a library supports |
| the tuple-dispatch pattern | context + extractor trait + handler trait with a tag + one blanket impl per arity + erasure |
| inference by unique candidate | the solver infers a type parameter because exactly one impl can apply |

## Book structure

Chapter numbers below are final; refer to other chapters as "Chapter N". Code
files are named after the chapter: `code/examples/chNN_*.rs`,
`code/compile_fail/chNN_*.rs`. The suggested file names are a starting point.
Each chapter ends with exercises; their solutions are in Appendix B
(`book/src/B-solutions.md`, see `tools/AUTHORING.md`).

---

## Preface — `00-preface.md`

Who the book is for; the puzzle (axum and Bevy accept any function, Rust has no
overloading); how the book teaches (build first, name later; every claim a
program); how it is verified; versions; how to read listings and diagnostics;
the libraries in `code/crates`; how the book is organized; the threads;
acknowledgment of the original paper.

## Part I — Overloading, the Rust Way

### Chapter 1 · One Name, One Item — `01-one-name-one-item.md`

- What overloading is, with a short description of Java/C++ overloading (no
  foreign code is compiled; a `text` block at most). Ad hoc vs parametric
  polymorphism (Strachey); static vs dynamic dispatch.
- Rust rejects overloaded names: two functions (E0428), two methods in one
  impl block (E0201), in two impl blocks (E0592). The one sanctioned overlap:
  the same method name in two traits, and the ambiguity error (E0034) with
  fully qualified syntax as the fix.
- Why: a function item is a value with its own unique type (`type_name`,
  `size_of_val` = 0); `let f = name;` must mean one thing; closure parameter
  inference; error messages; closed lists vs open traits.
- The taxonomy table: what can be overloaded (argument type, arity, return
  type, operands, bounds, optional arguments, syntax) and which Rust mechanism
  and chapter covers each.
- The teaser: a `mini-axum` app with handlers of five shapes and a `mini-bevy`
  app with a tuple of systems, run and shown, with a promise: by Chapter 11 the
  reader will know every line that makes them work.
- Road map.
- Programs: `ch01_fn_items_are_values`, `ch01_two_traits_same_name`,
  `ch01_teaser_axum`, `ch01_teaser_bevy`; compile-fail `ch01_duplicate_fn`
  (E0428), `ch01_duplicate_in_impl` (E0201), `ch01_duplicate_methods` (E0592),
  `ch01_ambiguous_method` (E0034).

### Chapter 2 · Overloading on Argument Types — `02-argument-types.md`

- A trait is an overload set: build a `Needle` trait (like `str::Pattern`)
  step by step for `char`, `&str`, `[char; N]` and closures; compare with what
  `str::find` accepts in std.
- Conversion traits as overloading: `Into<String>`, `AsRef<str>`,
  `AsRef<Path>`; `impl Trait` in argument position; the inner-function trick
  that std uses against code bloat (check `std::fs::read` in rust-src).
- First contact with coherence: the closure impl next to `impl Needle for char`
  compiles because the `Fn*` traits are `#[fundamental]` (check the comment in
  rust-src); a blanket impl over a non-fundamental foreign trait next to a
  concrete impl is rejected (E0119, "upstream crates may add a new impl").
- Index overloading (a `SliceIndex`-like trait: `text[4]`, `text[0..5]`,
  `text["wor"]`); operators with several right-hand sides (`Mul<f64>`,
  `Mul<V2>` for `f64`, `Mul<V2>` for `V2`).
- When no impl fits: E0277, and `#[diagnostic::on_unimplemented]` (stable since
  1.78; verify) to give the error a useful message.
- Programs: `ch02_needle_steps`, `ch02_std_pattern`, `ch02_conversions`,
  `ch02_inner_function`, `ch02_index`, `ch02_operators`; compile-fail
  `ch02_upstream_may_add` (E0119), `ch02_no_impl` (E0277),
  `ch02_custom_message` (E0277).

### Chapter 3 · Overloading on the Expected Type, and Optional Arguments — `03-expected-type-and-optional-arguments.md`

- Return-type overloading: `Default`, `str::parse` and `FromStr`, `collect`
  into `Vec`, `String`, `HashMap`, `Result<Vec<_>, _>`; `From`/`Into`; a
  `Zero` trait. How inference uses the expected type (annotations, arguments,
  return positions); the turbofish.
- When nothing fixes the type: E0282 and E0283, read label by label.
- Optional and default arguments: `Option<T>` parameters,
  `impl Into<Option<T>>`, `Default` with struct update syntax, builders.
- Arity overloading with a tuple argument: `connect("host")`,
  `connect(("host", 8080))`, `connect(("host", 8080, timeout))` through one
  trait implemented for `&str` and tuples; `std::net::ToSocketAddrs` does this
  (check its impls in rust-src). This is the bridge to Part II: overloading on
  a *tuple of argument types*.
- Programs: `ch03_parse_and_collect`, `ch03_expected_type`, `ch03_zero`,
  `ch03_optional_args`, `ch03_defaults_and_builders`, `ch03_tuple_arguments`,
  `ch03_to_socket_addrs`; compile-fail `ch03_cannot_infer` (E0282),
  `ch03_ambiguous_collect` (E0283).

### Chapter 4 · Overloading on Bounds: Autoref Specialization — `04-autoref-specialization.md`

- The wish: "use `Display` if the type has it, else `Debug`, else a
  placeholder". Plain generics cannot: `impl<T: Display>` and
  `impl<T: Debug>` overlap (E0119).
- Method lookup, step by step with experiments: the receiver candidates (by
  value, `&`, `&mut`, then one dereference and again), and why an impl whose
  `where` clause fails is skipped, not an error.
- Build the three-tier `describe!` macro; why it must be a macro.
- In the wild: anyhow's `anyhow!` (check anyhow 1.0.105, `src/kind.rs` and the
  macro) and clap's `value_parser!` (check clap_builder 4.6.10; count the
  levels).
- Limits: macro-only; concrete types only (a generic function picks the tier
  from its declared bounds: show it); visibility of the tier traits.
- Autoderef-based specialization for more tiers.
- Real specialization (`specialization`, `min_specialization`) is unstable;
  what it would look like (`rust,ignore`, checked on the 2026-12-22 nightly)
  and, in one paragraph, why it is hard.
- Programs: `ch04_method_lookup_order`, `ch04_describe_tiers`,
  `ch04_generic_limit`, `ch04_autoderef_tiers`, `ch04_anyhow_style`;
  compile-fail `ch04_overlapping_bounds` (E0119).

## Part II — The Building Blocks

### Chapter 5 · Functions as Types: Fn Traits, Closures and Tuples — `05-functions-as-types.md`

- Every function item and every closure has its own zero-sized type; function
  pointers and the coercions to them; two different function items in one
  variable (E0308).
- `Fn`, `FnMut`, `FnOnce`: what each promises, how captures decide which a
  closure implements, `move`.
- `Fn(A, B) -> R` is sugar for `Fn<(A, B), Output = R>`: the arguments form one
  tuple (the unstable spelling as `rust,ignore`; what std's docs say).
- The key mechanism of the book: a generic `F: Fn(A, B) -> R` lets inference
  read `A`, `B` and `R` off a function's signature. Show it with a
  `signature_of` helper that prints the inferred types. But one helper per
  arity: the question for Chapters 6 and 7.
- Closure signatures inferred from the expected bound; a closure with nothing
  to infer from (E0282).
- `Clone`/`Copy`/`Send`/`'static` for closures, decided by the captures.
- Erasure, first look: `Box<dyn Fn(A) -> R>` and a `Vec` of callbacks; why
  callbacks with *different* signatures cannot share a `Vec` (E0308): the
  problem the pattern solves.
- Programs: `ch05_unique_types`, `ch05_fn_pointers`, `ch05_fn_traits`,
  `ch05_signature_of`, `ch05_closure_inference`, `ch05_closure_captures`,
  `ch05_boxed_callbacks`; compile-fail `ch05_two_fn_items` (E0308),
  `ch05_closure_needs_annotation` (E0282), `ch05_mixed_signatures` (E0308).

### Chapter 6 · Coherence, Overlap and the Tag Parameter — `06-coherence-and-tags.md`

- Blanket impls and coherence; the overlap check. Why
  `impl<F: Fn(u8)> Handler for F` and `impl<F: Fn(u8, u8)> Handler for F`
  overlap (E0119) although no closure implements both: nothing in the type
  system forbids a type from implementing both (on nightly with `fn_traits` one
  can: `rust,ignore`, checked on the 2026-12-22 nightly).
- The fix: a trait type parameter that differs, `Handler<(u8,)>` and
  `Handler<(u8, u8)>`: the impl heads no longer unify.
- How the compiler finds `T` for a call: it tries the impls, only one can
  apply, and `T` is read off it. Print the inferred tag with `type_name`.
  Ambiguity when two could apply (E0283).
- Orphan rules: who may write which impl (E0117, E0210); `#[fundamental]`
  types and traits; negative reasoning: crate-local (`Component`/`Bundle` in
  mini-bevy, `PathSegment`/`FromPath` in mini-axum) vs "upstream crates may add
  a new impl".
- Unconstrained type parameters (E0207): why the tag must be a parameter of the
  trait.
- Tags in structs: E0392, `PhantomData`, and which one: `PhantomData<T>` vs
  `PhantomData<fn() -> T>` (variance, `Send`/`Sync`, drop check), shown with a
  non-`Send` tag (E0277). Zero-sized and uninhabited marker types.
- Programs: `ch06_tag_parameter`, `ch06_inferred_tag`,
  `ch06_local_negative_reasoning`, `ch06_phantom_markers`; compile-fail
  `ch06_overlap_without_tag` (E0119), `ch06_upstream_may_add` (E0119),
  `ch06_orphan` (E0117), `ch06_unconstrained` (E0207), `ch06_unused_param`
  (E0392), `ch06_phantom_not_send` (E0277), `ch06_ambiguous_tag` (E0283).

### Chapter 7 · The Tuple-Dispatch Pattern, Step by Step — `07-tuple-dispatch-step-by-step.md`

- Build a framework from scratch around a chat-bot `Message`, one runnable
  step at a time: (1) the context and an extractor trait; (2) a handler trait
  for one arity; (3) a second arity, the overlap, and the tag; (4) a macro for
  arities 0 to N; (5) fallible extraction with early return and a result type
  converted with `Into`; (6) erasure: a registry of boxed handlers keyed by
  command; (7) shared state.
- Read every diagnostic: an argument that is not an extractor (E0277), too many
  arguments, a handler that is not `Clone`.
- The pattern stated abstractly: context, extractor trait, handler trait with a
  tag, one blanket impl per arity, erasure. The pipeline diagram; the
  trait-solving walkthrough diagram (goal `F: Handler<?T>`, candidates by
  arity, sub-goals).
- The design axis: how each library chooses its tag (axum `(M, T1, .., Tn)`,
  Actix `(T1, .., Tn)`, Bevy `fn(P1, .., Pn) -> Out`, the curried variant),
  with pointers to Chapters 8–11 and 15.
- Programs: `ch07_step1_extractors` ... `ch07_step7_state`,
  `ch07_inferred_tags`; compile-fail `ch07_step3_overlap` (E0119),
  `ch07_not_an_extractor` (E0277), `ch07_too_many_arguments` (E0277),
  `ch07_not_clone` (E0277). Diagrams `ch07-pipeline.dot`, `ch07-solver.dot`.

## Part III — Inside the Frameworks

### Chapter 8 · Inside Axum: Extractors, Markers and the Router — `08-inside-axum.md`

- The notes service on `mini-axum`; what mini-axum keeps from axum 0.8.9 and
  what it leaves out.
- The two extractor traits and why there are two (the body can be consumed
  once); the default type parameter `M = ViaRequest`; the blanket `ViaParts`
  impl and why the marker keeps it coherent (without it: E0119, in a
  self-contained program).
- The per-arity impl: the initial segment and the last element, bounds by
  position; a body extractor that is not last (E0277 with the
  `on_unimplemented` note, read label by label); `all_the_tuples!`.
- Three families of handlers: arity zero (tag `((),)`), arities 1–16
  (`(M, T1, .., Tn)`), and plain values (`IntoResponseHandler`).
- Writing extractors: a user agent, an API key; rejections; `Option<T>` and
  `OptionalFromRequestParts` (an axum 0.8 change: compare with axum 0.7.9,
  whose source is available); `Result<T, T::Rejection>`.
- `IntoResponse`: overloading on what a handler returns.
- `State` and `FromRef`: extracting part of the state.
- The router and erasure in two steps: `MakeErasedHandler`'s function pointer
  forgets `T` at `get`; `with_state` forgets `S`; `HandlerService` and
  `PhantomData<fn() -> T>`. Diagram.
- Failure modes: ambiguity (a type that is both kinds of extractor, E0283),
  non-`Clone` handlers, `State<T>` without `FromRef` (E0277), `Option<T>` for a
  type that did not opt in (E0277), more than 16 arguments; what
  `#[diagnostic::do_not_recommend]` changes; `#[debug_handler]` in axum-macros.
- Programs: `ch08_notes_service`, `ch08_custom_extractors`,
  `ch08_optional_and_result`, `ch08_into_response`, `ch08_from_ref`,
  `ch08_erasure_steps`, `ch08_handler_families`; compile-fail (`extern=mini_axum`)
  `ch08_body_not_last`, `ch08_not_an_extractor`, `ch08_ambiguous_marker`,
  `ch08_not_clone`, `ch08_option_not_opted_in`, `ch08_state_without_from_ref`;
  self-contained `ch08_no_marker_overlap` (E0119). Diagram `ch08-erasure.dot`.

### Chapter 9 · Async Handlers, and Actix Web's Variant — `09-async-handlers-and-actix.md`

- Why a handler returns a future: the associated type `Future`; every
  `async fn` returns its own anonymous future type; boxing to name one type;
  the allocation per request; `std::future::Ready` for value handlers.
- What `block_on` does (`Waker::noop`, polling); what a real executor adds.
- `Send` everywhere: why; a handler that holds an `Rc` across an `.await`
  (E0277, "future cannot be sent between threads safely", read in full) and the
  fix.
- Async extractors: `-> impl Future<Output = ..> + Send` in the trait, `async fn`
  in the impls; why the trait cannot just say `async fn` (check axum-core 0.5.6).
- Async closures (stable since 1.85; verify) as handlers: what works.
- Actix Web 4.24.2: `Handler<Args>` with `call(&self, args)`, the tag is the
  argument tuple, `factory_tuple!`; `FromRequest` for tuples of extractors
  (extraction as one extractor that joins the futures); the payload taken once
  at run time instead of a type rule. Build a mini-actix (self-contained).
  Comparison table.
- Sequential (axum) vs joined (Actix) extraction, observed in a program.
- Programs: `ch09_handler_future`, `ch09_block_on`, `ch09_send_fix`,
  `ch09_async_closure`, `ch09_mini_actix`, `ch09_extraction_order`;
  compile-fail `ch09_rc_across_await` (E0277, `extern=mini_axum`),
  `ch09_sync_fn_handler` (E0277, `extern=mini_axum`).

### Chapter 10 · Inside Bevy I: System Parameters and Queries — `10-bevy-system-params.md`

- The simulation on `mini-bevy`; what mini-bevy keeps from bevy_ecs 0.20.1 and
  what it leaves out.
- The world: resources, entities, components; `Bundle` for one component and
  for tuples (overloading again, accepted thanks to crate-local negative
  reasoning; the blanket-over-`'static` version is rejected, E0119).
- `SystemParam`: `State`, the generic associated type `Item<'w, 's>`, the
  two-phase protocol `init_state`/`init_access` then `get_param`; compare with
  Bevy 0.20 (`unsafe trait`, `UnsafeWorldCell`, `validate_param`,
  `init_access` split from `init_state`; verify which version split them).
- `Res`, `ResMut`, `Local`; a tuple of parameters is a parameter (state,
  access, item are tuples); write a custom parameter.
- Queries: `QueryData` for `&T`, `&mut T`, `Entity`, `Option<D>` and tuples;
  the `Fetch` and `Item` GATs; why the `'static` bound sits on the
  `SystemParam` impl of `Query` and not on `QueryData` (elided lifetimes in a
  signature); iteration without a lending iterator.
- Access sets: registered before running; a conflict inside one system panics
  at initialization (shown with `catch_unwind`); Bevy's error codes for the
  same conflicts (check bevy_ecs 0.20.1 for the codes and messages).
- Programs: `ch10_simulation`, `ch10_world_and_bundles`,
  `ch10_param_protocol`, `ch10_local_state`, `ch10_custom_param`,
  `ch10_queries`, `ch10_access_conflicts`; compile-fail (`extern=mini_bevy`)
  `ch10_not_a_component`, `ch10_not_query_data`; self-contained
  `ch10_bundle_overlap` (E0119).

### Chapter 11 · Inside Bevy II: From Functions to Schedules — `11-bevy-systems-and-schedules.md`

- `SystemParamFunction<Marker>`: the marker is the function-pointer type
  `fn(P1, .., Pn) -> Out`; print inferred markers.
- The double higher-ranked bound, explained from the elided lifetimes in a
  user's signature (`Res<Score>` is `Res<'_, Score>`); the two ablations as
  compile-fail programs (only the first bound: E0308; only the second: E0283);
  why `for<'a> &'a mut Func`; the `call_inner` helper (the comment in
  bevy_ecs 0.20.1's `function_system.rs`).
- Systems with input: `In<T>`, the `HasSystemInput` tag, `pipe`.
- `System` and `FunctionSystem` (state, access, `PhantomData<fn() -> Marker>`).
- `IntoSystem<In, Out, Marker>` and its impls separated by tags
  (`IsFunctionSystem`, `IsExclusiveFunctionSystem`, `()`); exclusive systems.
  Bevy 0.14–0.19 had the three; 0.20 removed `IsExclusiveFunctionSystem` by
  making `&mut World` an ordinary system parameter, while mini-bevy keeps the
  older design because it shows one more tag.
- `IntoScheduleConfigs`: one system (its `IntoSystem` marker), the identity
  (`()`), tuples (`(ScheduleConfigTupleMarker, P1, .., Pn)`): compositional
  markers and nesting; run conditions are systems that return `bool`.
- Schedules: initialization, batches from access sets, the conflict list.
- What changed across Bevy versions (a table, every row verified in sources
  downloaded from crates.io).
- A function that is not a system (E0277 with the `on_unimplemented` message).
- Programs: `ch11_inferred_markers`, `ch11_double_bound`, `ch11_input_and_pipe`,
  `ch11_exclusive`, `ch11_into_system_tags`, `ch11_configs_and_conditions`,
  `ch11_batches`; compile-fail `ch11_only_inference_bound` (E0308),
  `ch11_only_semantic_bound` (E0283), `ch11_not_a_system` (E0277,
  `extern=mini_bevy`). Diagram `ch11-function-to-schedule.dot`.

## Part IV — Building Your Own

### Chapter 12 · Named Overload Sets — `12-overload-sets.md`

- `Overload<Args>`: a set is a zero-sized type with one impl per signature;
  write one by hand, then with `overload!` (walk through the `macro_rules!`)
  and call it with `ov!`.
- Sets are values: pass one to generic code.
- Clauses that differ in arity, argument types and return type.
- Pitfalls: numeric literals when several numeric clauses exist, a call with no
  matching clause (the `on_unimplemented` message), references in clauses.
- Methods: `#[overloads]` on an impl block: what it generates (the expansion as
  `rust,ignore`), receivers, associated functions as overloaded constructors,
  generic clauses (they become impl parameters) and an overlapping generic
  clause (E0119), mixed receivers (a `compile_error!`).
- Closed vs open sets; comparison with C++ and Java overloading.
- Programs: `ch12_by_hand`, `ch12_overload_macro`, `ch12_sets_as_values`,
  `ch12_overloads_methods`, `ch12_constructors`; compile-fail
  (`extern=overload_lab`) `ch12_no_matching_clause`, `ch12_ambiguous_argument`,
  `ch12_literal_fallback`, `ch12_overlapping_generic_clause`,
  `ch12_mixed_receivers`.

### Chapter 13 · Generating the Impls: Declarative and Procedural Macros — `13-generating-impls.md`

- One impl per arity, by hand, and why it does not scale.
- `macro_rules!`: repetition, one invocation per arity, the recursive technique
  that emits every prefix of a list (as `extractor_framework!` does), axum's
  initial-segment/last-element shape.
- Where libraries stop: std's tuple impls (12; a 13-tuple is not `Debug`:
  E0277), serde, axum, Bevy (verify each count in the sources).
- Procedural macros with only `proc_macro`: walk through `all_tuples!` and
  `all_tuples_split!` (token trees, building output, spans, `compile_error!`);
  the multi-name form (`variadics_please` 2.0.0 compatible); a tour of how
  `#[overloads]` parses an impl block without `syn`.
- Costs: compile time, code size, documentation (`#[doc(fake_variadic)]`,
  unstable; how variadics_please uses it).
- Programs: `ch13_by_hand`, `ch13_repetition`, `ch13_every_prefix`,
  `ch13_split_last`, `ch13_all_tuples`, `ch13_multiple_names`; compile-fail
  `ch13_thirteen_tuple` (E0277), `ch13_bad_macro_input` (`extern=overload_lab`).

### Chapter 14 · A Reusable Extractor Framework — `14-extractor-framework.md`

- A recipe: choose the context; an extractor trait whose error is the output;
  a handler trait with a tag; per-arity impls from a macro; erase at
  registration; test the negative cases.
- `extractor_framework!`: what it generates, line by line.
- Four domains: a CLI dispatcher (`Arg<T>`, `Flag`, `Rest`; a cursor makes
  order matter), a job queue (`Payload<T>`, `Attempt`, guard extractors), an
  event bus (handlers selected by event type), a dependency injection container
  (`Inject<T>`).
- Testing the negatives: compile-fail programs and an `assert_extractor`
  helper.
- Programs: `ch14_cli`, `ch14_jobs`, `ch14_event_bus`, `ch14_di_container`,
  `ch14_assert_extractor`; compile-fail (`extern=overload_lab`)
  `ch14_not_an_extractor`, `ch14_wrong_output`.

### Chapter 15 · Beyond the Arity Cap: Currying and Heterogeneous Lists — `15-beyond-the-arity-cap.md`

- Why there is a cap.
- Currying: recursion on the function arrow (`Curried<M>` with `Done` and
  `More<(A, M)>`), the call syntax `|a| move |b| ..`, the tag as the chain of
  steps (print it), nine and more arguments, extractors that observe the
  context; trade-offs.
- Heterogeneous lists: `HCons`/`HNil`, an `hlist!` macro, type-level append
  (a trait with an associated `Output`), tuple ↔ HList conversions; warp's
  filters (check warp 0.4.4: `Filter::and`, `Combine`, `HList`, `Func`); build
  a mini-warp that combines filters and calls a handler with the extracted
  values spread as arguments.
- The recursion limit; compile-time cost.
- Programs: `ch15_curried`, `ch15_curried_tags`, `ch15_hlist`, `ch15_append`,
  `ch15_mini_warp`; compile-fail `ch15_curried_not_an_extractor` (E0277).

## Part V — Understanding the Pattern

### Chapter 16 · Why It Works: Traits as a Logic Program — `16-traits-as-logic.md`

- Type classes and dictionary passing (Wadler and Blott), shown by translating
  a trait into an explicit struct of function pointers in Rust;
  monomorphization removes the dictionary; `dyn` brings back a vtable;
  `MakeErasedHandler` stores one entry of it.
- Impls as rules (Horn clauses); the trait solver as proof search; the handler
  rules written as inference rules (Unicode in a `text` block).
- Coherence as determinism: one proof per goal.
- Tags as proof terms: print the tags of axum handlers, Bevy markers and
  curried chains, and read them as derivations.
- Inference by unique candidate vs functional dependencies; consequences: two
  candidates (E0283), and a new impl elsewhere that breaks a working call
  (a before/after pair of programs); adding a blanket impl is a breaking change
  (check the Rust API evolution RFC by name and number before citing it).
- Variadics as a finite approximation.
- Openness: the expression problem; orphan rules (cite RFC numbers only after
  checking them).
- Programs: `ch16_dictionary_passing`, `ch16_proof_tags`,
  `ch16_unique_candidate_before`; compile-fail `ch16_two_candidates` (E0283),
  `ch16_unique_candidate_after` (E0283). Diagram `ch16-proof-tree.dot`.

### Chapter 17 · Effects, Order and Independence — `17-effects-order-independence.md`

- Extraction as a sequence of effects: axum extracts in order, each extractor
  sees `&mut Parts`, and the first rejection ends the call (a monad, in plain
  words); Actix joins independent extractions (an applicative); programs that
  show the difference (order, dependence through a cursor).
- The body as an affine resource: why it goes last; axum turns it into a type
  rule, Actix into a run-time fact (programs for both).
- Bevy: a parameter has a static part (its accesses, known before running) and
  a dynamic part (its value); accesses compose; independence of systems;
  commuting systems give the same world in either order (a program that runs a
  batch both ways); traces in plain words; aliasing XOR mutation lifted from
  references to systems.
- The key idea: tuple dispatch lets a library see the types of a function's
  inputs, so a signature becomes a declaration of what the function uses.
- Programs: `ch17_sequential_extraction`, `ch17_joined_extraction`,
  `ch17_affine_body`, `ch17_commuting_systems`, `ch17_static_analysis`.
  Diagram `ch17-independence.dot`.

### Chapter 18 · Pitfalls, Diagnostics and Design Guidelines — `18-pitfalls-and-design.md`

- A debugging checklist, each item with a program: "`F: Handler<_, _>` is not
  satisfied" and how to find the bad argument (an `assert_extractor` helper; a
  declarative `debug_handler!` macro written in the chapter; axum-macros'
  `#[debug_handler]`); long type names and the file rustc writes them to;
  E0283; non-`Clone` captures (wrap in `Arc`); closures with borrowed
  parameters (inference of higher-ranked closure signatures); handlers must be
  `'static` (a captured local borrow is rejected); `Send`; the arity cap.
- Diagnostics you can control: `#[diagnostic::on_unimplemented]` and
  `#[diagnostic::do_not_recommend]` (verify the stabilization versions), shown
  with and without.
- Design: when the pattern is worth it and when a method, an enum, a builder or
  a macro is better; tags are public API; adding blanket impls is a semver
  hazard; compile-time cost.
- Beyond stable Rust: overloaded call syntax with `fn_traits` and
  `unboxed_closures` (tested on the 2026-12-22 nightly, shown as `rust,ignore`),
  specialization, variadic generics (state only what you verified).
- Other languages (C++, Haskell's `printf`, Swift, Scala, Julia, TypeScript),
  described conservatively.
- Programs: `ch18_assert_extractor`, `ch18_debug_handler_macro`,
  `ch18_arc_capture`, `ch18_diagnostic_attributes`, `ch18_closure_params`;
  compile-fail `ch18_borrowed_param`, `ch18_captured_local_borrow`,
  `ch18_non_clone_capture`, `ch18_with_do_not_recommend`.

## Part VI — The Ecosystem

Published crates, explained by the trait they generate and compared with what the
book built by hand. Every crate is compiled and run; the text says when a crate
was last released, and does not rank them.

### Chapter 19 · Overloading from a Crate — `19-overloading-crates.md`

- Two families of overloading crates: the `Fn` traits on nightly (overloadable,
  overloading, overloadf, fn_overloads; `rust,ignore`), a trait over tuples or a
  macro on stable (function_group, function_overloading, polimorphism, invoke,
  overfn). Who implements what; what the wrong call looks like.
- invoke's swapped roles: a set open to other crates for single local types.
- bon: named, optional and default arguments, and a missing one as a compile
  error (typestate).
- spez (traits, concrete types only) against castaway (exact types, in generics).
- When to use a crate, own code, or neither.
- Programs: `ch19_function_group`, `ch19_function_overloading`, `ch19_overfn`,
  `ch19_open_set`, `ch19_bon_builder`, `ch19_spez_describe`,
  `ch19_castaway_generic`; compile-fail `ch19_function_group_no_tuple`,
  `ch19_function_group_no_clause`, `ch19_overfn_same_arity`, `ch19_foreign_tuple`,
  `ch19_bon_missing`.

### Chapter 20 · Tuples and Lists from Crates — `20-tuples-and-lists-from-crates.md`

- The book's `all_tuples!` against variadics_please; impl-trait-for-tuples (the
  tuple as the implementing type), fortuples and typle (the tuple as a parameter),
  all on Chapter 7's handler.
- `pluck` built by hand (E0119, then an index tag), then frunk's `pluck` and
  `sculpt`; the index tag as a proof with a position; missing
  (E0277 at `HNil`) and duplicated (E0284) elements.
- Dependency injection checked by the compiler, against Chapter 14's `TypeId` map.
- Programs: `ch20_all_tuples`, `ch20_impl_for_tuples`, `ch20_fortuples_handler`,
  `ch20_typle_handler`, `ch20_pluck_by_hand`, `ch20_frunk_pluck`, `ch20_static_injection`; compile-fail
  `ch20_impl_for_tuples_handler`, `ch20_pluck_overlap`, `ch20_frunk_missing`, `ch20_frunk_duplicate`,
  `ch20_static_injection_missing`.

### Chapter 21 · The Pattern in the Wild — `21-the-pattern-in-the-wild.md`

- The same handlers and systems on the miniatures and on the real axum and Bevy;
  the real tags, printed.
- rhai (five parameters, overloads chosen at run time), wasmtime (a signature as
  a value, `typed`), mlua (with and without the pattern), dptree (`Asyncify`, a
  check at startup), rmcp (four adapter tags).
- One table of all the libraries, and five questions for reading an unfamiliar API.
- Programs: `ch21_two_axums`, `ch21_two_bevys`, `ch21_real_tags`, `ch21_rhai`,
  `ch21_rhai_tags`, `ch21_wasmtime`, `ch21_dptree`; compile-fail
  `ch21_axum_body_not_last`, `ch21_bevy_not_a_system`, `ch21_wasmtime_string`.

## Part VII — Publishing a Library

The crate is `code/tupled/`. The chapters may be longer than the others. Every
decision about the crate is numbered where it is made ("**Decision N: ...**"), with
its reason and the alternative, and the end of Chapter 24 lists all of them. A
change to the crate that reverses a decision changes both places.

### Chapter 22 · From Lesson to Library — `22-from-lesson-to-library.md`

- What exists already, and what is worth publishing.
- Generic traits instead of a macro that writes traits; `Context`.
- The pattern in two halves (`Function`, `FromContext` for tuples), and why the
  compiler then names the wrong argument.
- `Fn` or `FnOnce + Clone`; `Into`; `Endpoint` and `bind`; which traits are sealed,
  and how; async without async support.
- Overload sets as values of the crate's type `Set<S>`; `call!`; error messages of
  macros; conditions (nested, invalid, misspelled) and `macro_rules!` input in
  `#[overloads]`.
- Programs: `ch22_two_halves`, `ch22_clones`, `ch22_async`; compile-fail
  `ch22_two_frameworks`, `ch22_lab_wrong_argument`, `ch22_wrong_argument`,
  `ch22_wrong_result`, `ch22_sealed`, `ch22_conflicting_clauses`,
  `ch22_invalid_condition`, `ch22_misspelled_condition` and others.

### Chapter 23 · One Crate, Four Environments — `23-one-crate-four-environments.md`

- `core`, `alloc`, `std`; a `static` table without a heap; the counting allocator.
- Features only add; `target_has_atomic`; a bare-metal user.
- Call syntax on nightly; the minimum Rust version, and what Rust 1.101 offers;
  `check.sh`.
- Programs: the examples of the crate; `code/commands/ch23_call_syntax.sh`;
  compile-fail `ch23_std_in_no_std`, `ch23_boxed_without_alloc`,
  `ch23_arc_without_atomics`, `ch23_feature_changes_a_type`,
  `ch23_fn_impl_on_stable` and others.

### Chapter 24 · Ready for crates.io — `24-ready-for-crates-io.md`

- Name, metadata, two packages, what is uploaded, licenses.
- The README as documentation and test; tests for rejected programs; docs.rs.
- Semantic versioning for a library of traits; contributors and AI; the dry run and
  the checklist of a first release; the release workflow with trusted publishing; what
  0.2.0 and 0.2.1 corrected, and what the next version will; the table of all decisions.
- Programs: `code/commands/ch24_package_list.sh`; compile-fail
  `ch24_semver_new_impl`.

## Appendices

- **A · Setting Up and Verifying the Examples** — `A-setup.md`
- **B · Solutions to the Exercises** — `B-solutions.md`
- **C · Error Catalogue** — `C-error-catalogue.md`
- **D · Quick Reference** — `D-quick-reference.md`
- **E · Glossary** — `E-glossary.md`
- **F · Further Reading** — `F-further-reading.md`
