# Appendix F · Further Reading

Every link below was opened and checked on 2026-12-24. Documentation moves;
when a link breaks, search for the title.

## The language

- *The Rust Programming Language* — the official book. Its chapters on traits,
  closures and advanced traits are the background this book assumes.
  <https://doc.rust-lang.org/book/>
- *The Rust Reference*, the pages most relevant to this book:
  - Implementations (inherent and trait impls, coherence and the orphan rules):
    <https://doc.rust-lang.org/reference/items/implementations.html>
  - Trait and lifetime bounds (including higher-ranked bounds):
    <https://doc.rust-lang.org/reference/trait-bounds.html>
  - Method call expressions (the lookup order behind autoref specialization):
    <https://doc.rust-lang.org/reference/expressions/method-call-expr.html>
  - Diagnostic attributes (`on_unimplemented`, `do_not_recommend`):
    <https://doc.rust-lang.org/reference/attributes/diagnostics.html>
  - Macros by example: <https://doc.rust-lang.org/reference/macros-by-example.html>
  - Procedural macros: <https://doc.rust-lang.org/reference/procedural-macros.html>
- *The Rustonomicon*, on `PhantomData` and on higher-ranked trait bounds:
  <https://doc.rust-lang.org/nomicon/phantom-data.html>,
  <https://doc.rust-lang.org/nomicon/hrtb.html>
- *The rustc development guide*, on how the compiler resolves trait bounds and
  checks coherence: <https://rustc-dev-guide.rust-lang.org/traits/resolution.html>,
  <https://rustc-dev-guide.rust-lang.org/coherence.html>

## The standard library

- The `Fn` trait, and through it `FnMut` and `FnOnce`:
  <https://doc.rust-lang.org/std/ops/trait.Fn.html>
- `PhantomData`: <https://doc.rust-lang.org/std/marker/struct.PhantomData.html>
- `ToSocketAddrs`, overloading on a tuple of arguments in std:
  <https://doc.rust-lang.org/std/net/trait.ToSocketAddrs.html>
- `Pattern`, the trait behind `str::find` and friends (unstable to implement,
  stable to use): <https://doc.rust-lang.org/std/str/pattern/trait.Pattern.html>

## RFCs

- RFC 1023, *Rebalancing coherence*:
  <https://rust-lang.github.io/rfcs/1023-rebalancing-coherence.html>
- RFC 2451, *Re-rebalancing coherence*:
  <https://rust-lang.github.io/rfcs/2451-re-rebalancing-coherence.html>
- RFC 1105, *API evolution* (which changes are breaking, including new blanket
  impls): <https://rust-lang.github.io/rfcs/1105-api-evolution.html>
- RFC 1210, *impl specialization*:
  <https://rust-lang.github.io/rfcs/1210-impl-specialization.html>
- RFC 1598, *generic associated types*:
  <https://rust-lang.github.io/rfcs/1598-generic_associated_types.html>
- RFC 3368, *the diagnostic attribute namespace*:
  <https://rust-lang.github.io/rfcs/3368-diagnostic-attribute-namespace.html>
- RFC 2397, *do_not_recommend*:
  <https://rust-lang.github.io/rfcs/2397-do-not-recommend.html>

## Release announcements

- Rust 1.78.0, which introduced the `#[diagnostic]` namespace and
  `#[diagnostic::on_unimplemented]`:
  <https://blog.rust-lang.org/2024/05/02/Rust-1.78.0/>
- Rust 1.85.0, which brought async closures and
  `#[diagnostic::do_not_recommend]`, and edition 2024:
  <https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/>

## Unstable features

- Tracking issue for specialization (RFC 1210):
  <https://github.com/rust-lang/rust/issues/31844>
- Tracking issue for the `Fn` traits (the `unboxed_closures` and `fn_traits`
  features): <https://github.com/rust-lang/rust/issues/29625>

## The libraries

The book describes these versions; the documentation links are pinned to them.

- axum 0.8.9: <https://docs.rs/axum/0.8.9/axum/>; the handler and extractor
  documentation, which explains the rules this book derives:
  <https://docs.rs/axum/0.8.9/axum/handler/index.html>,
  <https://docs.rs/axum/0.8.9/axum/extract/index.html>; the repository:
  <https://github.com/tokio-rs/axum>
- `#[debug_handler]`, in axum-macros 0.5.1 (the version axum 0.8.9 uses):
  <https://docs.rs/axum-macros/0.5.1/axum_macros/attr.debug_handler.html>
- bevy_ecs 0.20.1: <https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/>; Bevy's
  repository and site: <https://github.com/bevyengine/bevy>, <https://bevy.org/>
- variadics_please 2.0.0, the `all_tuples!` macro that Bevy uses:
  <https://docs.rs/variadics_please/2.0.0/variadics_please/>
- actix-web 4.24.2: <https://docs.rs/actix-web/4.24.2/actix_web/>; the
  repository: <https://github.com/actix/actix-web>
- warp 0.4.4: <https://docs.rs/warp/0.4.4/warp/>; the repository:
  <https://github.com/seanmonstar/warp>
- anyhow 1.0.105: <https://docs.rs/anyhow/1.0.105/anyhow/>

## The crates of Part VI

- Overload sets: function_group 0.2.4
  <https://docs.rs/function_group/0.2.4/function_group/>, function_overloading
  1.0.0 <https://docs.rs/function_overloading/1.0.0/function_overloading/>, invoke
  0.1.0 <https://docs.rs/invoke/0.1.0/invoke/>, overfn 0.1.2
  <https://docs.rs/overfn/0.1.2/overfn/>
- Builders and specialization: bon 3.11.0 <https://docs.rs/bon/3.11.0/bon/>, spez
  0.1.2 <https://docs.rs/spez/0.1.2/spez/>, castaway 0.2.4
  <https://docs.rs/castaway/0.2.4/castaway/>
- Tuples and lists: impl-trait-for-tuples 0.2.3
  <https://docs.rs/impl-trait-for-tuples/0.2.3/impl_trait_for_tuples/>, fortuples
  0.9.1 <https://docs.rs/fortuples/0.9.1/fortuples/>, typle 0.13.0
  <https://docs.rs/typle/0.13.0/typle/>, frunk 0.5.0
  <https://docs.rs/frunk/0.5.0/frunk/>
- Libraries that accept any function: rhai 1.27.0
  <https://docs.rs/rhai/1.27.0/rhai/>, wasmtime 52.0.1
  <https://docs.rs/wasmtime/52.0.1/wasmtime/>, mlua 0.12.3
  <https://docs.rs/mlua/0.12.3/mlua/>, dptree 0.5.1
  <https://docs.rs/dptree/0.5.1/dptree/>, rmcp 3.17.0
  <https://docs.rs/rmcp/3.17.0/rmcp/>

## Publishing

- *The Cargo Book*, the pages behind Part VII: publishing on crates.io
  <https://doc.rust-lang.org/cargo/reference/publishing.html>, the manifest
  <https://doc.rust-lang.org/cargo/reference/manifest.html>, features
  <https://doc.rust-lang.org/cargo/reference/features.html>, and SemVer
  compatibility, a list of breaking changes with examples
  <https://doc.rust-lang.org/cargo/reference/semver.html>
- *Rust API Guidelines*, a checklist for public interfaces:
  <https://rust-lang.github.io/api-guidelines/checklist.html>
- The policies of crates.io (names, deletion): <https://crates.io/policies>, and its
  page about trusted publishing: <https://crates.io/docs/trusted-publishing>
- docs.rs, how it builds documentation: <https://docs.rs/about/builds>
- *Keep a Changelog*: <https://keepachangelog.com/en/1.1.0/>
- Rust 1.101.0, whose list of news Chapter 23 goes through:
  <https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/>

## Articles

- David Tolnay, *Autoref-based stable specialization*, the case study that
  named the technique of Chapter 4:
  <https://github.com/dtolnay/case-studies/blob/master/autoref-specialization/README.md>
- Lukas Kalbertodt, *Generalized Autoref-Based Specialization*, which extends it
  to any number of levels with dereferences (autoderef specialization):
  <https://lukaskalbertodt.github.io/2019/12/05/generalized-autoref-based-specialization.html>

## Papers

These are the classic papers behind the ideas of Part V. They are cited by
author, title and venue; they are easy to find by title.

- Christopher Strachey, *Fundamental Concepts in Programming Languages*,
  lecture notes, 1967; published in *Higher-Order and Symbolic Computation*,
  2000. Where the terms *ad hoc* and *parametric* polymorphism come from.
- Philip Wadler and Stephen Blott, *How to make ad-hoc polymorphism less ad
  hoc*, POPL 1989. Type classes, and their translation into dictionary passing.
- Mark P. Jones, *Type Classes with Functional Dependencies*, ESOP 2000. The
  declared dependencies that Rust's traits do not have (Chapter 16).
- Philip Wadler, *The Expression Problem*, a message to the Java Genericity
  mailing list, 1998. Adding new kinds of data and new operations without
  changing existing code (Chapter 16).
- Oleg Kiselyov, Ralf Lämmel and Keean Schupke, *Strongly Typed Heterogeneous
  Collections*, Haskell Workshop 2004. Heterogeneous lists at the type level
  (Chapter 15).
- Conor McBride and Ross Paterson, *Applicative Programming with Effects*,
  Journal of Functional Programming, 2008. The applicative structure of joined
  extraction (Chapter 17).
- John Hughes, *Generalising Monads to Arrows*, Science of Computer
  Programming, 2000. Computations with a static part that can be analyzed before
  they run (Chapter 17).
- Antoni Mazurkiewicz, *Trace Theory*, in *Petri Nets: Applications and
  Relationships to Other Models of Concurrency*, Lecture Notes in Computer
  Science 255, 1987. Independence and the traces of concurrent programs
  (Chapter 17).
