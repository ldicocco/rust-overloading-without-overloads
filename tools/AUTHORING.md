# Authoring guide — *Overloading Without Overloads*

These are the conventions the book is written with. Follow them when you fix,
extend or update a chapter, so that the book stays consistent. The outline in
`book/OUTLINE.md` defines the scope of every chapter (numbers, topics, file
names, terminology). The README explains how to build the book and run the
code.

---

## 1. The reader, the tone, and teaching

- The reader **writes Rust** (ownership and borrowing, structs and enums,
  traits and generics, closures, iterators, `Result`, Cargo) and has used or
  seen a framework that accepts "any function". They are **not** compiler
  experts or type theorists: do not assume they know coherence, higher-ranked
  bounds, generic associated types, trait solving or monads. When the text uses
  such an idea, explain it the first time it appears in the chapter (or point
  back to the chapter that explains it).
- **This is a teaching book.** Every chapter follows the same arc:
  1. **A concrete problem first.** Open with a program the reader would want to
     write, or a puzzle (a call that compiles and should not, or the reverse).
  2. **Build in small, verified steps.** Grow the solution one change at a
     time. Each step is a runnable example or a compile-fail program, and the
     text says what changed and why. Prefer several short steps to one long
     listing. A reader who stops after any step should have working code.
  3. **Predict, then run.** At least once per major section, show code and ask
     the reader what will happen ("Before you run it: does this compile? What
     does it print?"), then show the output or the diagnostic.
  4. **Read every diagnostic with the reader**, label by label: what each arrow
     points at, what each note means, which line is the real cause. A
     diagnostic shown without a reading is a missed lesson.
  5. **Name it last.** State the general rule only after the reader has seen it
     work: "What we just did has a name: ...".
  6. **Connect.** Say how the step relates to axum or Bevy (with version and
     file), and to the threads of the book (see OUTLINE.md).
- **Why before how.** Before a rule, say what problem it solves. After a rule,
  say what it means in plain words and show it in a program. Prefer one
  well-chosen example worked out completely over three sketched ones.
- **Every claim is a program.** Each statement about what the compiler accepts
  or rejects is backed by a file that compiles (and whose output is shown) or a
  file that is rejected (and whose diagnostics are shown).
- Introduce a concept with a minimal snippet, then build up. Never drop a long
  listing without a walkthrough. When a listing is long, show it in parts
  (anchors) with prose between them.
- No hype, no filler, no emojis, no HTML. Voice: clear, friendly, precise, second
  person ("you"), American spelling. Use "we" for things we do together.
- Be honest about the limits of a model or a miniature. When the text
  simplifies, say so. When mini-axum or mini-bevy differs from the real library,
  say how.

## 2. Accuracy

1. **Every Rust snippet that claims to be working code comes from a file that
   compiles** with the pinned toolchain (Rust 1.101.0, edition 2024, see
   `code/rust-toolchain.toml`), included with `{{#include}}` (section 4). A
   fragment that is not compiled (pseudo-code, an expansion such as "the macro
   generates this", code from another crate, unstable syntax) uses the fence
   ```` ```rust,ignore ```` and the text makes clear it is not compiled.
2. **Every Rust program that must be rejected is a file in
   `code/compile_fail/`**, and the diagnostics shown are included from its
   `.stderr` snapshot, which `tools/run_examples.py --bless` captures from the
   real compiler. Never type or edit a diagnostic by hand.
3. **Every output shown is included from `code/output/<example>.txt`**, which
   `tools/run_examples.py --bless` captures from a real run.
4. **Verify every API, error code and message against the installed toolchain**
   (`rustc --explain E0xxx`, the standard library source in rust-src), not
   against memory. Much of what is online describes older editions and
   compilers.
5. **Real libraries are cited at the versions in OUTLINE.md, checked in their
   source.** Most of them are unpacked in the local Cargo registry once a
   project has depended on them (`~/.cargo/registry/src/index.crates.io-*/`:
   axum-0.8.9, axum-core-0.5.6, bevy_ecs-0.20.1, bevy_app-0.20.1,
   anyhow-1.0.105, clap_builder-4.6.10, variadics_please-2.0.0, serde-1.0.230,
   tower-service-0.3.3, and older versions such as axum-0.7.9, axum-core-0.4.5
   and bevy_ecs-0.19.1). Crates that are not there can be downloaded from
   `https://static.crates.io/crates/<name>/<name>-<version>.crate` (a gzipped
   tarball) into a scratch directory outside the repository; actix-web-4.24.2,
   actix-http-3.23.3, warp-0.4.4 and sqlx-core-0.9.1 were checked this way.
   When a library releases a new version, diff the old and new sources and
   check every file the book cites before changing the version in the text.
   Name the version and the file when you describe a library's internals
   ("in bevy_ecs 0.20.1, `src/system/function_system.rs`"). Quote source code
   only verbatim, in a `rust,ignore` block, and keep quotes short.
6. **Unstable features** are described as such, with the date of the nightly
   you checked (`rustc +nightly --version`: 1.103.0-nightly, 2026-12-22), and
   the reader is told to check the current status. Never claim a stabilization
   you have not verified.
7. **Links.** Do not put URLs in chapters. Refer to documentation and papers by
   name; Appendix F lists the verified links. Bibliographic references (authors,
   titles, venues, years) must be ones you are sure of; when unsure, describe
   the idea without the citation.
8. If something cannot be made to work, simplify the example or explain the
   limitation honestly. Never paper over it.

## 3. Where things go

```
book/src/NN-slug.md                 chapter sources (file names from OUTLINE.md)
book/src/X-slug.md                  appendices (A, B, C, ...)
book/src/SUMMARY.md                 the order of chapters, parts and appendices
book/diagrams/chNN-*.dot            Graphviz sources of the diagrams
book/images/chNN-*.svg              rendered diagrams (generated from .dot)
code/examples/chNN_*.rs             runnable single-file examples (package book-examples)
code/output/chNN_*.txt              example outputs (generated, --bless)
code/compile_fail/chNN_*.rs         programs that must be rejected
code/compile_fail/chNN_*.stderr     their diagnostics (generated, --bless)
code/crates/*                       the libraries (mini-axum, mini-bevy,
                                    overload-lab, overload-macros)
code/ecosystem/                     a second workspace, with crates.io
                                    dependencies: the examples of Part VI
code/tupled/                        a third workspace: the crate of Part VII,
                                    with check.sh
code/commands/chNN_*.sh             commands whose output the book shows
```

`book/chapters/` (Markdown only), the book PDF, the `.txt` and `.stderr`
snapshots and the README's table of contents are generated: edit the sources and
rebuild them. Per-chapter PDFs are previews: they are written to
`book/.build/chapters/`, which is not part of the repository.

- The workspace has **no crates.io dependencies**, except in Part VI, whose
  examples are in `code/ecosystem/examples/` (see section 5). Examples may use the
  workspace libraries (`use mini_axum::...`, `use mini_bevy::...`,
  `use overload_lab::...`) or be self-contained. Self-contained is better when
  the point is a mechanism the reader should see whole.
- **The libraries are frozen for chapter authors.** Do not edit
  `code/crates/**`: other chapters' diagnostics point at line numbers in them.
  Include library code through the existing `ANCHOR` regions (list them with
  `grep -rn "ANCHOR:" code/crates`). If you need something the libraries do not
  have, build it in your example. If a library has a bug, report it to the
  maintainer instead of fixing it.
- Code follows `code/rustfmt.toml` (`max_width = 88`, so that lines fit on a
  printed page). Format files with `rustfmt --edition 2024 <files>` (run from
  `code/`). Compile-fail programs are formatted too.
- Zero compiler warnings in examples (the harness fails on any). Readability
  first: descriptive names, comments that explain *why*.

## 4. Markdown format

The book is built from `book/src/*.md` into per-chapter Markdown and PDF files
plus a full-book PDF (pandoc → Typst). Write **GitHub-flavored Markdown** only.

### Chapter skeleton

```markdown
# Coherence, Overlap and the Tag Parameter   <- H1 = title only; NO chapter number

Opening: 1–3 paragraphs: the concrete problem or puzzle.

**In this chapter you will learn:**          <- bold line + 5–8 bullets
- ...

## First major section                       <- H2 for sections, H3 for subsections
...
## Common confusions                         <- required: 3–6 short entries
## Summary                                   <- bullet list of key takeaways
## Exercises                                 <- 4–6 numbered exercises, each with a
                                                "*Hint:* ..." line
```

The build adds "Chapter N" automatically — do not number headings. Refer to other
chapters as "Chapter 7", and to sections of other chapters by topic rather than
by exact title (titles may change). Use H2/H3/H4 only. A heading may contain
inline code.

**Length:** roughly 4,500–7,500 words of prose per chapter, plus code. Depth
beats breadth, but the topics listed in OUTLINE.md must be covered.

### Exercises and solutions

- Exercises are meant to be done with the compiler at hand: predict, then
  check. Mix kinds: "predict the output/diagnostic", "extend the example",
  "write an extractor/impl/macro", "explain why".
- Every exercise has a solution in Appendix B, `book/src/B-solutions.md`, in the
  chapter's section (`## Chapter N · Title`), one `###` heading per exercise:

```markdown
## Chapter 6 · Coherence, Overlap and the Tag Parameter

### Exercise 1

Prose, and code included from a verified file:

{{#include ../../code/examples/ch06_ex1_two_tags.rs:solution}}
```

  Code in solutions lives in `code/examples/chNN_exK_<slug>.rs` (runnable) or
  `code/compile_fail/chNN_exK_<slug>.rs` (rejected), with its output or
  diagnostics included like any other program. A solution that is an
  explanation is prose.

### Including code

Mark regions in source files with anchor comments, `// ANCHOR: name` /
`// ANCHOR_END: name`, and include them with a path **relative to the Markdown
file**:

````markdown
```rust
{{#include ../../code/examples/ch07_step3_tag.rs:handler}}
```

```text
{{#include ../../code/output/ch07_step3_tag.txt}}
```

```rust
{{#include ../../code/crates/mini-axum/src/handler.rs:handler_trait}}
```

```rust
{{#include ../../code/compile_fail/ch07_step3_overlap.rs:impls}}
```

```text
{{#include ../../code/compile_fail/ch07_step3_overlap.stderr}}
```
````

- `{{#include path}}` includes a whole file; `{{#include path:10:20}}` lines 10–20.
  Avoid line ranges for source files (they silently go stale). For a long
  `.stderr` snapshot a range is acceptable, for example to show only the first of
  two near-identical errors; say in the text that the rest is omitted.
- Anchor lines and the `// harness:` line are stripped; the region is dedented.
- Anchors may nest/overlap; names must be unique within a file.
- Mention the file a snippet comes from in the prose the first time
  (e.g. "the full program is in `code/examples/ch07_step3_tag.rs`").
- The line numbers in a diagnostic refer to the whole source file, not to the
  excerpt shown above it. That is fine; do not renumber anything.
- Say plainly before or after each program whether it compiles: "This version
  compiles:" / "The compiler rejects it:".
- Check the includes with `python3 tools/build_book.py check book/src/NN-*.md`.

### Other blocks

- Fences: `rust`, `rust,ignore`, `text` (program output, diagnostics, inference
  rules), `sh` (commands the reader types), `toml`. Code in other languages is
  rare, short, in a `text` fence, and the text says it is not compiled.
- Callouts (GitHub alerts), used sparingly — at most ~1 per 800 words:
  `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`, `> [!CAUTION]`.
  Use `[!NOTE]` for version notes ("In axum 0.7 ...", "Since Rust 1.85 ...").
- Figures: an image alone in its paragraph becomes a captioned figure:
  `![The four stages of the pattern.](../images/ch07-pipeline.svg)`
  The alt text **is** the caption: write a full sentence, without `<` or `>`
  (the PDF drops them as HTML); put code in backticks.
- Tables: pipe tables, ≤ 5 columns, short cells. Tables are the best format for
  comparisons ("axum / Actix", "you write / the macro generates").
- Mathematics: avoid TeX math. Write type-level statements as code
  (`F: Handler<(M, A, B), S>`) and inference rules in a `text` block with
  Unicode (`⊢`, `∀`, `∧`, `→`), sparingly.

## 5. Code conventions

### Rust examples

- File: `code/examples/chNN_<slug>.rs`.
- Line 1 is the harness directive, then an inner doc comment:

```rust
// harness: run
//! Step 3: a second arity overlaps the first, and a tag parameter separates them.
//!
//! Run with: `cargo run --example ch07_step3_tag`
```

- **Harness directive grammar** (used by `tools/run_examples.py`):
  - `// harness: run [timeout=SECONDS]` — must build without warnings and exit
    with code 0; its standard output is compared with `code/output/<name>.txt`.
  - `// harness: build-only` — only compiled (rare).
- Examples are deterministic (no `HashMap` iteration order in the output, no
  timing, no addresses), finish within a second or two, and print concise
  output meant to be shown in the book. Use `assert!`/`assert_eq!` where they
  make a point: an example is also a test.
- `std::any::type_name` output is shown in the book; it is stable for a pinned
  compiler but its format is not guaranteed by Rust, and the text should say so
  once per chapter where it matters.
- To show a panic message (for example a conflict detected at initialization),
  catch it with `std::panic::catch_unwind` and print the payload, after
  silencing the default hook (`std::panic::set_hook(Box::new(|_| {}))`), so that
  the example still exits with code 0 and its stdout is deterministic.
- Keep examples focused (~15–100 lines). Several anchors in one file are fine
  when the book shows several steps of the same program.

### Compile-fail programs

- File: `code/compile_fail/chNN_<slug>.rs`, compiled on its own as a library
  (`rustc --edition 2024 --crate-type lib -A warnings --check-cfg 'cfg()'`), so it
  needs no `main`.
  Name the function that plays the caller `caller` (or something descriptive)
  and make it `pub`.
- Line 1 lists what it must produce:

```rust
// harness: compile-fail E0119
//! Two blanket impls of the same trait overlap, even though no closure could
//! implement both `Fn(u8)` and `Fn(u8, u8)`.
```

- A diagnostic without an error code is checked by a quoted text:
  `// harness: compile-fail "is not general enough"`. Codes and texts can be
  mixed.
- `extern=` links workspace libraries: `// harness: compile-fail E0277
  extern=mini_axum` (several: `extern=mini_bevy,overload_lab`). The harness
  builds the workspace libraries first. Spans inside the libraries appear in the
  diagnostics with paths relative to `code/`.
- `workspace=ecosystem` links the crates of `code/ecosystem/` instead, by the names
  in `extern=`, for example `workspace=ecosystem extern=frunk`. Paths into their
  source are rewritten to `$CARGO_REGISTRY/<crate>-<version>/...`.
- `edition=2021` compiles the file with an older edition, only where the book
  shows how an edition changed the rules.
- Keep them tiny (5–30 lines) so the diagnostic is short and to the point.
  Prefer one error per file; when a file must show two errors, say so.
- Paths into the standard library's source are rewritten to the portable
  `/rustc/<hash>/...` form, and the file name in "the full name for the type
  has been written to ..." is normalized; such notes are noisy: include the
  snapshot with a line range that stops before them when they add nothing.

### The ecosystem workspace

- `code/ecosystem/Cargo.toml` asks for exact versions (`=x.y.z`) and its
  `Cargo.lock` is committed: diagnostics quote the source of these crates.
- To upgrade a crate, change its version, run `cargo update -p <crate>`, run the
  harness with `--only ch19`, `ch20`, `ch21`, and read the differences before
  blessing them. Then check the statements about its source in the text.
- Outputs go to `code/output/` and compile-fail programs to `code/compile_fail/`,
  like all others.

### The crate of Part VII

- `code/tupled/` is a published crate, and not frozen. Its rules are in its
  `CONTRIBUTING.md`: no `unsafe`, nothing from `std`, features only add, Rust 1.94.
  Run `./check.sh` after a change; its steps are independent and can run at the same
  time, each with its own `CARGO_TARGET_DIR`.
- Chapters 22 to 24 quote its source through `ANCHOR` regions, and diagnostics point at
  its line numbers: run the harness with `--only ch22`, `ch23`, `ch24` and `tupled`.
- Every decision about the crate is numbered in the text, `**Decision N: ...**`, with
  its reason and the alternative, and listed at the end of Chapter 24. Update both.
- Its examples carry no harness directive, because they are published. They are always
  run, and their snapshots are `code/output/tupled_<name>.txt`.
- Compile-fail programs can say `features=none` (or a list) and
  `target=thumbv6m-none-eabi`; both link the crate `tupled` built that way. `cfg=NAME`
  sets a `#[cfg(NAME)]`.
- `code/commands/chNN_<slug>.sh` starts with `# harness: command [needs=nightly]`, runs
  in `code/tupled/`, and its output goes to `code/output/`.

### Running the harness while other people work

Several chapters may be written at the same time. Give your runs their own
Cargo target directory so that builds do not block each other. The harness runs
Cargo from `code/`, so the path must be absolute:

```sh
CARGO_TARGET_DIR=$PWD/code/target/chNN python3 tools/run_examples.py --only chNN --bless
```

Only bless your own chapter's files (`--only chNN`).

## 6. Diagrams

Use Graphviz for concept diagrams (0–2 per chapter where they genuinely help:
the stages of the pattern, the trait solver's search, the erasure steps, which
systems may run together). The source goes in `book/diagrams/chNN-name.dot`;
`python3 tools/build_book.py diagrams` renders it to `book/images/chNN-name.svg`.

Shared visual language (keep it consistent across the book):

```dot
digraph G {
  graph [bgcolor="white", fontname="Helvetica", fontsize=11, pad=0.2, nodesep=0.35, ranksep=0.45];
  node  [shape=box, style="rounded,filled", fontname="Helvetica", fontsize=11,
         color="#475569", fillcolor="#f1f5f9", penwidth=1.2, margin="0.12,0.06"];
  edge  [color="#475569", fontname="Helvetica", fontsize=10, arrowsize=0.7];
  // Type / trait / goal            fillcolor="#dbeafe" color="#1d4ed8"
  // Accepted / compiles / chosen   fillcolor="#dcfce7" color="#15803d"
  // Value / runtime / data         fillcolor="#ffedd5" color="#c2410c"
  // Rejected / conflict            fillcolor="#fee2e2" color="#b91c1c"
  // Neutral / other                fillcolor="#f1f5f9" color="#475569"
}
```

Keep diagrams small (≤ ~15 nodes), labels short, and use Unicode (`→`, `∀`)
rather than TeX. Write `fontname="Helvetica"` as in the template: the build
replaces every font with STIX Two Math when it renders the diagrams.

## 7. Checklist

1. Every example: zero warnings; runs according to its harness directive;
   snapshot blessed and reviewed (`python3 tools/run_examples.py --only chNN`).
2. Every compile-fail program fails with the listed codes or texts; `.stderr`
   blessed and reviewed.
3. `python3 tools/build_book.py check book/src/NN-*.md book/src/B-solutions.md`
   passes.
4. The chapter follows the skeleton and the teaching arc of section 1, covers
   every topic OUTLINE.md lists for it, and every exercise has a solution.
5. The PDF of the chapter looks right
   (`python3 tools/build_book.py pdf --only NN --no-book`, then open
   `book/.build/chapters/NN-*.pdf`).
6. The generated files are rebuilt: `python3 tools/build_book.py all`
   (maintainer).
