# Preface

Rust has no function overloading. You cannot write two functions called `area`,
one for a circle and one for a rectangle; you cannot give a method a second
version with one more argument. The compiler refuses, and the reasons are good
ones. And yet, if you have written a web service with axum, you have passed
functions of every shape to `get` and `post`:

```rust,ignore
async fn health() -> &'static str { "ok" }
async fn show(Path(id): Path<u32>, State(db): State<Db>) -> Json<Note> { ... }
async fn create(State(db): State<Db>, Json(note): Json<NewNote>) -> StatusCode { ... }

let app = Router::new()
    .route("/health", get(health))
    .route("/notes/{id}", get(show))
    .route("/notes", post(create));
```

and if you have written a game or a simulation with Bevy, you have handed
`add_systems` a whole tuple of functions, each with its own parameters:

```rust,ignore
app.add_systems(Update, (movement, collisions, update_score, draw_hud));
```

`get` is one function, and it accepts an `async fn` with no arguments and one
with two arguments of unrelated types; `post`, built the same way, accepts a
third shape. `add_systems` is one method, and it accepts any combination of
functions whose parameters it knows how to fill in. That looks a lot like
overloading. How does a language without overloading do it?

This book answers that question, completely, and then goes further. The answer
is not a trick hidden in a macro: it is a combination of ordinary language
features (traits, blanket implementations, tuples, a type parameter that does
nothing but keep implementations apart, and one macro invocation per number of
arguments), and once you see how they fit together you can read the error
messages these frameworks produce, design APIs of your own in the same style,
and know when not to.

## Who this book is for

You write Rust: ownership and borrowing, structs and enums, traits and generics,
closures and iterators are familiar. You have used axum or Bevy, or at least
seen code like the snippets above, and you have wondered how it works, or met an
error such as

```text
the trait bound `fn(String, Method) -> impl Future<Output = String> {handler}: Handler<_, _>` is not satisfied
```

and could not tell what was wrong with your function. You do not need to know
anything about type theory or the internals of the compiler. When the book uses
an idea such as coherence, a higher-ranked trait bound or a generic associated
type, it explains it from the beginning, with programs.

## How this book teaches

Every chapter starts from a concrete program, something you would want to
write, and grows it in small steps. Each step is a complete program that the
compiler accepts, or one that it rejects; either way you see exactly what the
compiler says, and the text reads it with you, label by label. Often the book
asks you to predict what will happen before it shows you: predicting, then
checking, is how the rules stick. The general rule comes last, once you have
seen it work, and gets a name only then.

The book builds the frameworks it explains. Part II builds a small framework
from scratch, one verified step at a time. Part III then opens miniature
versions of axum and Bevy, which keep their traits, type parameters and marker
types close to the originals (the chapters point out each difference that
matters) but leave out everything else (HTTP, I/O, threads, `unsafe` code), so
that you can read every line that matters. Part IV turns the pattern into tools
of your own. Only Part V names the theory, after you have used everything it
explains.

Every chapter ends with a summary and exercises. The exercises are meant to be
done with the compiler at hand, and Appendix B has worked solutions, each one a
verified program.

## How this book is verified

Every program in this book is a file in the accompanying `code/` directory, and
every listing is included from those files when the book is built. Parts I to V
use only the standard library. The programs of Part VI, which compares published
crates, are in a second Cargo workspace, `code/ecosystem/`, with exact versions.
The crate of Part VII is in a third, `code/tupled/`. The compiler is pinned to
**Rust 1.100.1** with **edition 2024**; `tupled` is also tested with the oldest
compiler it supports and with a nightly one.

The book makes two kinds of claims about programs, and both are checked
mechanically:

- **"This compiles."** The program is a runnable example in `code/examples/`. It
  must build without a single warning and run to completion, and its output must
  match the output shown in the book, which was captured from a real run.
- **"This is rejected."** The program is in `code/compile_fail/`. It must fail
  with the error codes or messages it declares, and the diagnostics shown in the
  book are the compiler's own output, captured verbatim. Nothing in a diagnostic
  is retyped or edited, except that the trailing "aborting due to ..." lines are
  removed and the few machine-specific paths are written in a portable form
  (Appendix A lists exactly which).

A script, `tools/run_examples.py`, recompiles every program and compares every
output and diagnostic with the snapshots in the book. With the option `--tests`,
it also runs the tests of the four libraries the book builds. Appendix A
explains how to run it, and how to use it to see what changes when you try a
newer compiler.

The book also makes claims about real libraries: what a trait in axum looks
like, which tag Bevy uses for a tuple of systems. Each of those was checked in
the source of the latest release at the time of writing, and the text names the
version and the file. The main ones are **axum 0.8.9** (with axum-core 0.5.6),
**bevy_ecs 0.20.1**, **actix-web 4.24.2**, **warp 0.4.4**, **anyhow 1.0.105**
and **clap_builder 4.6.10**; a few others (serde, sqlx-core, variadics_please)
appear in passing. The crates of Part VI are named with their versions there.
These libraries change their surface between versions far
more often than the language changes; the patterns underneath have been stable
for years. When you read their source, read the version you use.

Some features are not stable yet: implementing the `Fn` traits by hand,
specialization, variadic generics. The book describes them where they matter,
says that they are unstable, and gives the date of the nightly compiler that was
checked. Their status will change; check it before you rely on it.

## How to read the listings

Each listing is introduced in the text, and the text says whether it compiles.
Listings come in four kinds:

| Fence | Comes from | Means |
|---|---|---|
| `rust` from `code/examples/` | a runnable example | compiles without warnings; its output follows in a plain block |
| `rust` from `code/compile_fail/` | a program that must be rejected | does not compile; the diagnostics follow |
| `rust` from `code/crates/` | one of the book's libraries | compiles, and is tested |
| `rust` marked as not compiled | written in the text | an expansion ("the macro generates this"), code from another crate, or unstable syntax |

The programs of Part VI are in `code/ecosystem/examples/`, and the examples of the
crate `tupled` in `code/tupled/examples/`. They are treated in the same way.

The first time a listing appears, the text names its file. Listings often show
only part of a file (the part that matters); the line numbers in a diagnostic
always refer to the whole file, so they may not match the excerpt above them.
Open the file when you want the full context, and run it:

```sh
cd code
cargo run --example ch07_step3_tags
```

Diagnostics are part of the lesson. The errors produced by trait-heavy code
have a reputation for being unreadable, and some of them are long. They are also
precise, once you know their vocabulary: "the trait bound ... is not satisfied"
names the obligation that failed, "required for ... to implement ..." walks back
from that obligation to the call you wrote, and "the following other types
implement trait" lists the impls the compiler considered. The book reads them
with you until you can do it alone.

## The code

Besides the examples, `code/` contains four small libraries, which the book
builds, explains and then uses:

- `mini-axum`, axum's handler machinery in miniature: the `Handler` trait and
  its blanket implementations, one per number of arguments up to sixteen, the
  two extractor traits and their marker
  types, `IntoResponse`, `State`, and a router that erases the handlers' types
  in the same two steps as axum.
- `mini-bevy`, Bevy's ECS in miniature: a world of resources and components,
  system parameters, queries, function systems with Bevy's markers and its
  curious double higher-ranked bound, schedules that work out which systems
  could run in parallel.
- `overload-lab`, the reusable constructions of Part IV: named overload sets
  with call-like syntax, and a macro that generates the whole framework
  mechanism for a context of your choice.
- `overload-macros`, the procedural macros that generate one implementation per
  number of arguments, and an attribute that overloads methods by their
  arguments, written without any dependencies.

## How the book is organized

**Part I, Overloading, the Rust Way** (Chapters 1–4), starts from what Rust
refuses and why, and covers the everyday forms of overloading that Rust does
have: traits that accept several argument types, implementations chosen by the
type you expect back, optional arguments, and the stable trick that anyhow and
clap use to choose an implementation by the traits a type implements.

**Part II, The Building Blocks** (Chapters 5–7), looks at functions as typed
values, at the coherence rules that decide which implementations may coexist,
and at the tag parameter that makes room for many. Chapter 7 assembles them into
a framework, built from scratch.

**Part III, Inside the Frameworks** (Chapters 8–11), takes apart axum's
extractors, markers and router; follows its handlers into async code and
compares them with Actix Web's; and does the same for Bevy's system parameters,
queries, systems and schedules.

**Part IV, Building Your Own** (Chapters 12–15), builds named overload sets for
functions and methods, generates implementations with declarative and procedural
macros, packages the framework mechanism into one reusable macro, and removes
the limit on the number of arguments with curried functions and heterogeneous
lists.

**Part V, Understanding the Pattern** (Chapters 16–18), explains why it all
works, reading traits as a small logic program and tags as the proofs the
compiler finds; looks at what the order of extraction means and how Bevy decides
which systems may run together; and collects the pitfalls, the diagnostics and
the design questions.

**Part VI, The Ecosystem** (Chapters 19–21), looks at what others have published:
crates for overloading, builders and specialization, for impls over tuples and for
heterogeneous lists, compared with what you built by hand; the miniatures of
Part III next to the real axum and Bevy; and the same pattern in five unrelated
libraries.

**Part VII, Publishing a Library** (Chapters 22–24), turns the lessons into a crate
for other people, `tupled`: its traits and its error messages, one source for
servers and for microcontrollers without a heap, and everything that crates.io
and its users expect. Every decision is written down with its reason.

The **appendices** are for reference: setting up and verifying the examples,
solutions to the exercises, a catalogue of the compiler errors in the book, a
quick reference, a glossary and a list of further reading.

A few threads run through all of it. *One name, one item; one trait, many
impls*: Rust moves overloading from names to traits. *The compiler can see a
function's parameter types*: a single generic bound lets a library read them off
any function. *The tag is the proof*: the type parameter that keeps
implementations apart records which one was chosen, and you can print it.
*Erase late*: keep types while the information in them is needed, then forget
them. And *open, but fragile*: anyone can add an extractor with one impl, and
the price is paid in coherence rules, in inference that depends on there being
exactly one candidate, and in diagnostics that need help.

## Acknowledgments

This book grew out of an earlier, much shorter paper, *Overloading Without
Overloads*, which dissected axum 0.7 and Bevy 0.14–0.17 with miniatures compiled
by rustc 1.75. Its material was rechecked against Rust 1.100 and the current
releases of every library it discusses, corrected where they had moved on, and
rewritten and extended into the chapters that follow. The original paper and
its code are kept in the repository's `reference/` directory.

The book relies on the work of the people who build and document these
libraries and the language: the authors and maintainers of axum, Tokio and
Tower, of Bevy, of Actix Web and warp, of anyhow and clap, and of *The Rust
Programming Language*, *The Rust Reference* and the *rustc development guide*.
Where the book describes how one of their libraries works, it describes a
version it has read, and where it simplifies, it says so. Appendix F lists the
sources.
