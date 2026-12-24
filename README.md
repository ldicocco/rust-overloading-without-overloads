# Overloading Without Overloads

*How Axum and Bevy Accept Any Function: Traits, Tuples, Tags and Ad Hoc
Polymorphism in Rust*

by Luciano Di Cocco

[![CI](https://github.com/ldicocco/rust-overloading-without-overloads/actions/workflows/ci.yml/badge.svg)](https://github.com/ldicocco/rust-overloading-without-overloads/actions/workflows/ci.yml)

Rust has no function overloading, yet axum's `get` accepts an `async fn` with no
arguments, one with two and one with five, and Bevy's `add_systems` accepts a
whole tuple of functions with different parameters. This book explains how, and
teaches you to do it yourself.

It is a teaching book for programmers who write Rust every day. It starts from
the forms of overloading Rust does have (traits over argument types, inference
from the expected type, optional arguments, autoref specialization), builds the
pattern behind axum and Bevy from scratch in small verified steps, takes apart
miniature but faithful versions of both frameworks, turns the pattern into
reusable tools (named overload sets, a framework generator, procedural macros,
curried handlers with no limit on the number of arguments), and only then
explains why it works: traits as a logic program, tags as proofs, and how Bevy
turns function signatures into a schedule. Then it compares all of it with
the crates that exist: for overloading, builders, specialization, tuples and
heterogeneous lists, and five more libraries that accept any function. The last
part turns the lessons into a crate of its own, `tupled`, for stable Rust and
`no_std`, and prepares it for crates.io, with a reason for every decision.

Every program in the book is a file in [`code/`](code/), compiled with a pinned
**Rust 1.100.1** (edition 2024). Programs that the book says compile are run, and
their output is compared with the book; programs that the book says are rejected
are compiled, and their diagnostics are compared, verbatim, with the book.
Statements about real libraries were checked in the source of **axum 0.8.9**,
**bevy_ecs 0.20.1**, **actix-web 4.24.2**, **warp 0.4.4**, **anyhow 1.0.105**
and **clap_builder 4.6.10**; the crates compared in Part VI are pinned to exact
versions in [`code/ecosystem/Cargo.toml`](code/ecosystem/Cargo.toml).

- **Read the whole book:** [`book/Overloading-Without-Overloads.pdf`](book/Overloading-Without-Overloads.pdf)
- **Read chapter by chapter:** every chapter in Markdown, with the code inlined, in [`book/chapters/`](book/chapters/)
- **Run the code:** a Cargo workspace in [`code/`](code/), with the book's
  libraries in [`code/crates/`](code/crates/)

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — Overloading, the Rust Way**

| | Chapter |
|---|---|
| 1 | [One Name, One Item](book/chapters/01-one-name-one-item.md) |
| 2 | [Overloading on Argument Types](book/chapters/02-argument-types.md) |
| 3 | [Overloading on the Expected Type, and Optional Arguments](book/chapters/03-expected-type-and-optional-arguments.md) |
| 4 | [Overloading on Bounds: Autoref Specialization](book/chapters/04-autoref-specialization.md) |

**Part II — The Building Blocks**

| | Chapter |
|---|---|
| 5 | [Functions as Types: Fn Traits, Closures and Tuples](book/chapters/05-functions-as-types.md) |
| 6 | [Coherence, Overlap and the Tag Parameter](book/chapters/06-coherence-and-tags.md) |
| 7 | [The Tuple-Dispatch Pattern, Step by Step](book/chapters/07-tuple-dispatch-step-by-step.md) |

**Part III — Inside the Frameworks**

| | Chapter |
|---|---|
| 8 | [Inside Axum: Extractors, Markers and the Router](book/chapters/08-inside-axum.md) |
| 9 | [Async Handlers, and Actix Web's Variant](book/chapters/09-async-handlers-and-actix.md) |
| 10 | [Inside Bevy I: System Parameters and Queries](book/chapters/10-bevy-system-params.md) |
| 11 | [Inside Bevy II: From Functions to Schedules](book/chapters/11-bevy-systems-and-schedules.md) |

**Part IV — Building Your Own**

| | Chapter |
|---|---|
| 12 | [Named Overload Sets](book/chapters/12-overload-sets.md) |
| 13 | [Generating the Impls: Declarative and Procedural Macros](book/chapters/13-generating-impls.md) |
| 14 | [A Reusable Extractor Framework](book/chapters/14-extractor-framework.md) |
| 15 | [Beyond the Arity Cap: Currying and Heterogeneous Lists](book/chapters/15-beyond-the-arity-cap.md) |

**Part V — Understanding the Pattern**

| | Chapter |
|---|---|
| 16 | [Why It Works: Traits as a Logic Program](book/chapters/16-traits-as-logic.md) |
| 17 | [Effects, Order and Independence](book/chapters/17-effects-order-independence.md) |
| 18 | [Pitfalls, Diagnostics and Design Guidelines](book/chapters/18-pitfalls-and-design.md) |

**Part VI — The Ecosystem**

| | Chapter |
|---|---|
| 19 | [Overloading from a Crate](book/chapters/19-overloading-crates.md) |
| 20 | [Tuples and Lists from Crates](book/chapters/20-tuples-and-lists-from-crates.md) |
| 21 | [The Pattern in the Wild](book/chapters/21-the-pattern-in-the-wild.md) |

**Part VII — Publishing a Library**

| | Chapter |
|---|---|
| 22 | [From Lesson to Library](book/chapters/22-from-lesson-to-library.md) |
| 23 | [One Crate, Four Environments](book/chapters/23-one-crate-four-environments.md) |
| 24 | [Ready for crates.io](book/chapters/24-ready-for-crates-io.md) |

**Appendices**

| | Chapter |
|---|---|
| A | [Setting Up and Verifying the Examples](book/chapters/A-setup.md) |
| B | [Solutions to the Exercises](book/chapters/B-solutions.md) |
| C | [Error Catalogue](book/chapters/C-error-catalogue.md) |
| D | [Quick Reference](book/chapters/D-quick-reference.md) |
| E | [Glossary](book/chapters/E-glossary.md) |
| F | [Further Reading](book/chapters/F-further-reading.md) |
<!-- toc:end -->

## The libraries

The book builds four small libraries and uses them in its examples, and a fifth
one, `tupled`, which is published. They have no dependencies outside the standard
library.

| Crate | What it is |
|---|---|
| [`mini-axum`](code/crates/mini-axum/) | axum's handler machinery in miniature: `Handler<T, S>` with one blanket impl per arity, `FromRequestParts` and `FromRequest<S, M>` with the `ViaParts`/`ViaRequest` markers, `IntoResponse`, `State`/`FromRef`, and a router that erases handlers in axum's two steps |
| [`mini-bevy`](code/crates/mini-bevy/) | Bevy's ECS in miniature: `SystemParam` with its generic associated type, `Res`/`ResMut`/`Local`, `Query`, function systems with Bevy's markers and double higher-ranked bound, `IntoSystem`, `pipe`, schedules with run conditions and parallel batches |
| [`overload-lab`](code/crates/overload-lab/) | named overload sets (`overload!`, `ov!`) and `extractor_framework!`, which generates the whole handler mechanism for any context type |
| [`overload-macros`](code/crates/overload-macros/) | `all_tuples!`, `all_tuples_split!` and the `#[overloads]` attribute, procedural macros written without `syn` or `quote` |
| [`tupled`](code/tupled/) | the crate of Part VII: handlers for any context and overload sets, `no_std`, with or without `alloc`; on [crates.io](https://crates.io/crates/tupled) |

## Running the code

The toolchain is pinned in `code/rust-toolchain.toml` (Rust 1.100.1 with
`rustfmt` and `rust-src`); with [rustup](https://rustup.rs) installed, it is
downloaded on first use. The workspace declares `rust-version = "1.100"`, so an
older compiler is refused with a clear message instead of failing on newer
language features.

```sh
cd code
cargo run --example ch07_step3_tags     # runnable examples: examples/chNN_*.rs
cargo test --workspace                 # the libraries' tests and doctests
```

The examples of Part VI (Chapters 19–21) use crates from crates.io, so they are in
a separate workspace; the rest of the book builds without a network connection:

```sh
cd code/ecosystem
cargo run --example ch21_two_axums
```

The crate of Part VII is in a workspace of its own too. `check.sh` builds and tests it
in every configuration that its README promises:

```sh
cd code/tupled
cargo run --example bot
./check.sh
```

To verify everything the book shows (every example and its output, every program
that must be rejected and its diagnostics, the libraries' tests):

```sh
python3 tools/run_examples.py --tests            # everything
python3 tools/run_examples.py --only ch08        # one chapter
python3 tools/run_examples.py --only ch08_body_not_last --show   # print a diagnostic
python3 tools/run_examples.py --only ch08 --bless                # rewrite the snapshots
```

## Repository layout

```text
book/
  src/            chapter sources (Markdown with {{#include}} directives) + SUMMARY.md
  chapters/       generated: one .md per chapter, code inlined
  diagrams/       Graphviz sources of the diagrams; images/ has the rendered SVGs
  Overloading-Without-Overloads.pdf   generated: the complete book
  OUTLINE.md      the book's outline (scope of every chapter)
code/
  examples/       runnable single-file examples (chNN_*.rs)
  output/         snapshots of the examples' output, included in the book
  compile_fail/   programs that must be rejected, with their diagnostics (.stderr)
  crates/         mini-axum, mini-bevy, overload-lab, overload-macros
  commands/       shell commands whose output the book shows
  ecosystem/      a second workspace, with crates.io dependencies (Part VI)
  tupled/         a third workspace: the crate of Part VII, with check.sh
  rust-toolchain.toml, Cargo.toml, rustfmt.toml
tools/
  build_book.py   check / md / diagrams / pdf / readme / all
  run_examples.py verify every program, diagnostic and library test
  pdf_build.py, pandoc/, typst/   the PDF pipeline (pandoc -> Typst)
  AUTHORING.md    conventions used to write the book
reference/
  overloading-without-overloads-v0.pdf   the original paper this book grew out
                  of (rustc 1.75, axum 0.7.9, Bevy 0.14-0.17), kept for reference
  overload-lab-v0.zip   its LaTeX sources and code
```

## Rebuilding the book

The chapter Markdown in `book/src/` includes code directly from the sources, so
the text always shows the code that compiles. To regenerate the per-chapter
Markdown, the book PDF and this README's table of contents:

```sh
python3 tools/build_book.py check    # validate includes, anchors and image links
python3 tools/build_book.py all      # diagrams + chapters/*.md + book PDF + README toc
```

Requirements: Python 3.11+, [pandoc](https://pandoc.org) 3.x,
[Typst](https://typst.app) 0.13+ and Graphviz (`dot`). The PDF template uses the
Charter, Avenir Next and Menlo fonts when they are installed and falls back to
Libertinus Serif, Helvetica and DejaVu Sans Mono.

## License

- **Code** (`code/`, `tools/`, and the programs, library, macros and captured
  outputs of the original paper in `reference/`): available under either the
  [MIT license](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at
  your option.
- **Book** (`book/`: text, diagrams, images and the generated Markdown and PDFs;
  and the text of the original paper in `reference/`: its LaTeX sources and
  PDF): licensed under [CC BY-NC-SA 4.0](book/LICENSE). Code excerpts in the
  book and in the paper are also available under the code license.

This book is an independent work. It is not affiliated with or endorsed by the
Rust project, or by the authors of axum, Bevy, Actix Web, warp, anyhow, clap or
any other library it discusses; their names are used only to refer to their
work.
