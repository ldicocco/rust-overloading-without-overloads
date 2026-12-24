# Appendix A · Setting Up and Verifying the Examples

All the code in this book lives in the `code/` directory of the book's
repository: a Cargo workspace with no dependencies outside the standard library,
and next to it a second one, `code/ecosystem/`, for the crates of Part VI. It
contains the book's runnable examples, the programs that must be rejected,
and four small libraries that the book builds and then uses. This appendix
explains how to install the right compiler, run the examples, see the
diagnostics of the rejected programs, run the libraries' tests, and use the
verification script, including how to use it to see what changes when you try
a newer compiler.

**In this appendix you will:**
- install the pinned toolchain with rustup
- find your way around the workspace and its libraries
- run an example, and see the diagnostics of a program that must be rejected
- verify the whole book with `tools/run_examples.py`
- compare the book's diagnostics with those of another compiler version

## Installing the toolchain

Install Rust with rustup if you have not already. The workspace pins its
compiler in `code/rust-toolchain.toml`:

```toml
# The book shows real compiler diagnostics, so the exact compiler is pinned.
# rustup installs it automatically the first time you run cargo here.
# rust-src is the standard library's source: rust-analyzer needs it, and with it
# installed rustc quotes standard-library code in some notes, which the
# diagnostic snapshots contain.
[toolchain]
channel = "1.101.0"
components = ["rustfmt", "rust-src"]
```

You do not need to install Rust 1.101.0 by hand: the first time you run `cargo`
or `rustc` inside `code/`, rustup reads this file and installs the toolchain
with the two listed components. `rust-src` is the source of the standard
library. Editors need it to navigate into the standard library, and with it
installed rustc quotes standard-library code in a few notes, which is what the
book's diagnostics show. To check which compiler is active:

```sh
cd code
rustup show active-toolchain   # 1.101.0-... (overridden by '.../code/rust-toolchain.toml')
rustc --version                # rustc 1.101.0 (4fe83d837 2026-12-22)
```

If you use rust-analyzer, note that the workspace is one directory below the
repository root. The repository contains a `.vscode/settings.json` that points
rust-analyzer at `code/Cargo.toml`; for other editors, open `code/` as the
project, or configure the linked project the same way.

## The workspace

```text
code/
  Cargo.toml            the package book-examples, and the workspace
  examples/             runnable single-file examples, chNN_*.rs
  output/               the captured output of every example
  compile_fail/         programs that must be rejected, with their .stderr
  crates/
    mini-axum/          axum's handler machinery in miniature
    mini-bevy/          Bevy's ECS in miniature
    overload-lab/       overload sets and the framework generator
    overload-macros/    all_tuples!, all_tuples_split!, #[overloads]
  ecosystem/            a workspace of its own, with crates.io dependencies
    examples/           the runnable examples of Part VI, ch19_* to ch21_*
  tupled/               a workspace of its own: the crate of Part VII
    check.sh            checks it in every configuration
  commands/             shell commands whose output the book shows
```

The four libraries are ordinary crates of the workspace. The examples use them
as dependencies (`use mini_axum::{Router, get};`), and the chapters include
their source. Each library documents itself; to read the documentation with
the source links:

```sh
cd code
cargo doc --workspace --no-deps --open
```

`mini-axum` mirrors the types and traits of axum 0.8.9 and axum-core 0.5.6, and
`mini-bevy` those of bevy_ecs 0.20.1. Both leave out everything that is not
about types: there is no HTTP and no I/O in `mini-axum`, and no parallelism,
change detection or `unsafe` code in `mini-bevy`. Chapters 8 and 10 list the
differences.

## Running the examples

Runnable examples are single files in `code/examples/`, named after the chapter
that uses them: `ch07_step3_tags.rs` belongs to Chapter 7. Each one starts with a
line such as `// harness: run` (for the verification script, see below) and a
doc comment that says what it shows and how to run it:

```sh
cd code
cargo run --example ch07_step3_tags
```

Every example builds without warnings and prints the output that the book
shows. Change them freely: they are small, and most of the exercises start from
one. The solutions to the exercises (Appendix B) are examples too, named
`chNN_exK_*.rs`.

### The examples of Part VI

Chapters 19 to 21 compare crates from crates.io. Their examples are in
`code/ecosystem/`, and you run them from there:

```sh
cd code/ecosystem
cargo run --example ch19_function_group
```

The first build downloads and compiles about 200 packages, wasmtime and Bevy's ECS
among them, so it takes longer than anything else in the book and needs a network
connection. It is a separate workspace so that the rest of the book needs neither.
`Cargo.toml` asks for exact versions (`=0.8.9`), and `Cargo.lock` pins everything
below them, because a diagnostic that quotes a crate's source would change with
every release.

### The crate of Part VII

`code/tupled/` is the crate that Chapters 22 to 24 prepare for crates.io. Its
examples are run from its own folder, and its script checks every configuration:

```sh
cd code/tupled
cargo run --example bot
cargo run --example no_alloc --no-default-features
./check.sh test
```

Without an argument, `check.sh` runs all six steps. Three of them need something that
the book does not need otherwise: Rust 1.94.0, a nightly toolchain, and the target
`thumbv6m-none-eabi` for the pinned compiler. The script says what is missing and
installs nothing itself. The commands are:

```sh
rustup toolchain install 1.94.0 --profile minimal
rustup toolchain install nightly --profile minimal
cd code && rustup target add thumbv6m-none-eabi
```

## Seeing the diagnostics of a rejected program

The programs in `code/compile_fail/` are not part of the Cargo package (they
would stop it from building). Each one is a small library, with no `main`
function, that the compiler must reject. Its first line lists the error codes or
messages it must produce, and the libraries it uses, for example:

```rust
// harness: compile-fail E0277 extern=mini_axum
```

Its diagnostics are stored next to it, in a file with the extension `.stderr`.
The easiest way to see them yourself is to ask the verification script to
compile the program and print what the compiler says:

```sh
python3 tools/run_examples.py --only ch08_body_not_last --show
```

A program without `extern=` can also be compiled with `rustc` alone, from the
`code/` directory, the same way the script does:

```sh
cd code
rustc --edition 2024 --crate-type lib --emit=metadata -A warnings \
      -o /tmp/out.rmeta compile_fail/ch06_overlap_without_tag.rs
```

`--crate-type lib` says that there is no `main` to look for, `--emit=metadata`
stops after type checking (no code is generated), and `-A warnings` hides
warnings that are not part of the lesson, such as unused variables. The script also
passes `--check-cfg 'cfg()'`, as Cargo does, so that rustc notices a misspelled condition
(one program of Chapter 22 needs it). A program
with `extern=` needs the libraries it names: the script builds them with
`cargo build --workspace --lib` and passes each one to `rustc` with
`--extern name=path`, which is why `--show` is the simpler way. The programs of
Part VI also have `workspace=ecosystem` on the first line, and are linked with the
crates of that workspace. In Part VII, `features=` chooses the features of `tupled`,
and `target=thumbv6m-none-eabi` compiles for a microcontroller. Where that target is
not installed, the script skips the program and says so.

The script makes the diagnostics independent of the machine they were captured
on, in four ways, and only these: paths into the standard library's source are
written as rustc's `/rustc/<commit>/library/...`; paths into the source of a
downloaded crate are written as `$CARGO_REGISTRY/<crate>-<version>/...`; paths into
the repository are
relative to `code/` (`crates/mini-axum/src/routing.rs`); and when rustc writes a
very long type name to a file, the name of that file, which depends on a
temporary directory and a hash, is replaced by `<program>.long-type.txt`. The
summary lines at the end ("aborting due to ...", "For more information about
this error ...") and trailing spaces are removed. Nothing else in a diagnostic
is ever edited.

## Verifying everything

`tools/run_examples.py` is the script that keeps the book honest. From the root
of the repository:

```sh
python3 tools/run_examples.py                  # every example and compile-fail program
python3 tools/run_examples.py --only ch08      # one chapter (ch19 to ch21 need crates.io)
python3 tools/run_examples.py --rust           # only the runnable examples
python3 tools/run_examples.py --compile-fail   # only the programs that must fail
python3 tools/run_examples.py --tests          # also the libraries' tests and doctests
```

For each runnable example, it builds the example (failing on any warning), runs
it, and compares its standard output with the snapshot in `code/output/`, which
is what the book includes. For each compile-fail program, it compiles the file,
checks that compilation fails with the declared codes or messages, and compares
the complete diagnostics with the `.stderr` snapshot. With `--tests`, it also
runs `cargo test` for every package of the three workspaces, which runs the unit tests
and documentation examples of the libraries. A line of output per program
and a final count tell you whether everything matches:

```text
ok   rust          ch07_step3_tags                        0.4s
ok   compile-fail  ch07_step3_overlap                     0.1s
...
2 passed, 0 failed
```

When something differs, the script prints a diff between the snapshot and what
the compiler produced. Three options change what it does:

- `--bless` rewrites the snapshots from the current results. Authors use it after
  changing an example; you can use it after an experiment, to see the new
  diagnostics in the files.
- `--codes-only` checks only that each compile-fail program fails with its
  declared codes and messages, not that the full text is identical.
- `--show` prints the diagnostics of every compile-fail program it checks.

The repository's continuous integration runs the same script, with `--tests`,
and the steps of `code/tupled/check.sh`, on every push to the main branch and on every pull request.

## Trying a newer (or older) compiler

Diagnostics change from release to release, usually for the better. To see how
your compiler differs from the one the book was verified with, override the
pinned toolchain for one run with the `RUSTUP_TOOLCHAIN` environment variable,
which takes precedence over `rust-toolchain.toml`:

```sh
RUSTUP_TOOLCHAIN=stable python3 tools/run_examples.py --codes-only
RUSTUP_TOOLCHAIN=stable python3 tools/run_examples.py --compile-fail
```

The first command answers the important question: does every program that the
book says is rejected still fail for the same reason, and does every example
still compile and print the same output? The second shows the exact differences
in wording, which are usually harmless (a reworded label, an extra help line, a
different list of "the following other types implement trait"). If a program
that should fail now compiles, the language has changed: look first at the
places where the book discusses unstable features (specialization, variadic
generics, the `Fn` traits), which are the most likely to move.

An older compiler gets less far. Every package of the workspace inherits
`rust-version = "1.101"` from the `[workspace.package]` table of
`code/Cargo.toml`: the oldest compiler the code is known to build with. Cargo
refuses to build a package whose `rust-version` is newer than the active
compiler, so with Rust 1.100.1, for example, every example fails with "rustc
1.100.1 is not supported by the following packages", and the script stops at the
first compile-fail program that needs the libraries. To try anyway, lower
`rust-version` in your copy of `code/Cargo.toml`, or run a single example with
`cargo run --ignore-rust-version --example <name>`; a failure may then simply
mean that the code uses something your compiler does not have.

## Nightly-only experiments

A few places in the book show features that are only available on the nightly
compiler: implementing the `Fn` traits by hand (Chapters 6 and 18) and
specialization (Chapters 4 and 18). Those snippets are marked as not compiled by
the verification script. To try them, install a nightly toolchain and compile a
file with it explicitly:

```sh
rustup toolchain install nightly
rustc +nightly --edition 2024 --crate-type lib --emit=metadata -o /tmp/out.rmeta file.rs
```

The book's statements about nightly behavior were checked with
`rustc 1.103.0-nightly (2026-12-22)`. Nightly changes every day: if the result
differs, check the status of the feature in its tracking issue.

## Reading the real libraries

The chapters that describe axum, Bevy, Actix Web, warp, anyhow and clap name the
version and the file each statement was checked in. The easiest way to read the
same sources is through Cargo, which downloads a crate's source into its local
registry when a project depends on it. In a scratch project (the `=` asks for
exactly that version; without it, Cargo would pick the newest compatible one):

```sh
cargo new --lib scratch && cd scratch
cargo add axum@=0.8.9 bevy_ecs@=0.20.1
cargo fetch
ls ~/.cargo/registry/src/*/ | grep -E '^(axum|bevy_ecs)-'
```

## Building the book

You do not need to build the book to use it, but if you want to rebuild the PDFs
after changing an example, the repository's README lists the requirements
(Python 3.11, pandoc 3, Typst and Graphviz) and the commands. The short version:

```sh
python3 tools/build_book.py check   # includes, anchors and image links
python3 tools/build_book.py all     # diagrams, Markdown, PDFs, the README's contents
```

## Summary

- The compiler is pinned in `code/rust-toolchain.toml` (Rust 1.101.0, edition
  2024); rustup installs it on first use.
- Run an example with `cargo run --example chNN_name` from `code/`.
- See the diagnostics of a rejected program with
  `python3 tools/run_examples.py --only <name> --show`.
- `python3 tools/run_examples.py` verifies every program, output and diagnostic;
  `--only`, `--bless`, `--codes-only`, `--show` and `--tests` select, update,
  relax, print and extend the checks.
- `RUSTUP_TOOLCHAIN=<toolchain>` runs the verification with another compiler;
  Cargo refuses one older than the workspace's `rust-version`, 1.101.
