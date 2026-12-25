# Chapter 24 · Ready for crates.io

`cargo publish` takes a few seconds, and it cannot be undone. The version that
you upload can never be replaced, only followed by another one. Every mistake in
it is public and permanent: the missing license file, the README that does not
compile, the trait that you wish you had not made public.

That sounds more frightening than it is. Almost everything that can go wrong can
be checked beforehand, most of it by a machine. This chapter goes through the
package `tupled` in the order in which a visitor meets it: the name and the page
on crates.io, the documentation, the first error message, the second version.
Then it presses the button, and says what happened. The last section collects every
decision about the crate, from this chapter and the two before it, in one table.

**In this chapter you will learn:**
- what crates.io requires in a manifest, what it shows, and what you can leave
  out
- how to publish a library and its procedural macro as two packages that act as
  one
- how to see exactly which files you are about to upload
- how to make the README a test, and how to test programs that must not compile
- which changes to a trait-based library are breaking, and why some of them
  surprise
- how to write rules for contributors, including those who work with AI
- the steps of a first release, and what to do when something is wrong
  afterwards

## The name and the page

**Decision 34: the name is `tupled`.** Names on crates.io are given to whoever
comes first, forever. We wanted one that says what the crate does, that can be
typed after `use` without a hyphen, and that is not already taken. The mechanism
in one word is this: arguments, *tupled*. Names with "handler" in them suggest a
web framework, and names with "overload" describe only half of the crate. When we
chose them, in December 2026, `tupled` and `tupled-macros` were free. A name is
yours only after the first upload, and until then somebody else may take it, so
this is the first line of the checklist below. Reserving a name with an empty crate
is not a way out: the policies of crates.io call that name squatting.

Here is the part of `code/tupled/Cargo.toml` that crates.io reads:

```toml
[package]
name = "tupled"
description = "Accept functions of any signature, and overload your own: axum-style handlers and overload sets for any context, no_std and without alloc"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true
readme = "README.md"
keywords = ["handler", "extractor", "overloading", "dispatch", "no_std"]
categories = ["rust-patterns", "no-std", "no-std::no-alloc", "embedded"]
include = [
    "/src/**/*.rs",
    "/tests/**/*.rs",
    "/examples/**/*.rs",
    "/README.md",
    "/CHANGELOG.md",
    "/LICENSE-*",
]
```

`description` and `license` are required. The rest helps people to find the
crate and to judge it. The fields that end in `.workspace = true` come from a
table that both packages share, so that the version and the license are written
once.

**Decision 35: metadata that is true, and none that is redundant.** The
description says what the crate *does* before it says what it resembles, because
it is the only sentence that most people will read. Five keywords and five
categories are allowed. The categories must be on a fixed list, which we
checked: `no-std::no-alloc` exists, and it is exactly the shelf we belong on.
There is no `homepage`, because the Cargo book asks you to omit it when it would
repeat the repository. There is no `documentation` either: crates.io links to
docs.rs by itself.

**Decision 36: the first version is 0.1.0.** Cargo reads version numbers from
the first digit that is not zero. From 0.1.0 to 0.1.1 is compatible, and from
0.1.x to 0.2.0 may break anything. That is an honest description of a design
that no stranger has used yet. A version 1.0 would promise that the traits of
Chapter 22 are final, after no feedback at all. Staying at 0.x for years is a
mistake of its own; we will move to 1.0 when a release goes by without a wish to
change a trait.

## Two packages that act as one

A crate with `proc-macro = true` can export procedural macros and nothing else
(Chapter 13). So `#[overloads]` needs a package of its own, `tupled-macros`. The
user should not notice:

```toml
[features]
default = ["alloc", "macros"]
# `boxed`, and `Endpoint` for `Box`, `Rc` and `Arc`.
alloc = []
# The `#[overloads]` attribute.
macros = ["dep:tupled-macros"]
# Call syntax for overload sets, `area(2.0, 5.0)`. Needs a nightly compiler and
# is exempt from semantic versioning.
nightly = []

[dependencies]
tupled-macros = { version = "=0.2.2", path = "macros", optional = true }
```

**Decision 37: users depend on `tupled` only, which re-exports the attribute and
requires exactly the matching version of the macro crate.** The requirement is
written with an equals sign, as in `version = "=0.1.0"`, and that sign is the point.
The code that the attribute generates and the library are one
design in two packages. With the ordinary requirement `"0.1.0"`, Cargo could
combine an old library with a newer macro crate, and nobody has ever tested that
pair. With the equals sign, the two are always released and used together. The
README of `tupled-macros` says in its first paragraph that you want `tupled`
instead.

The entry has both a `path` and a `version`. In this repository, Cargo uses the
path. In the uploaded package the path is removed and the version remains, which
is why both must be there, and why the macro crate has to be uploaded first.

There is a knot in this. The documentation of `#[overloads]` has examples, they
are tests, and they use `call!` from `tupled`. So the macro crate needs the
library for its tests, and the library needs the macro crate. Cargo allows such
a circle for `dev-dependencies`. But when you upload the first of the two, the
other does not exist on crates.io yet. The solution is a development dependency
with a path and *without* a version, `tupled = { path = ".." }`. Cargo drops
such an entry from the uploaded manifest.

**Decision 38: the crate has its own workspace inside the book's repository,
with a committed `Cargo.lock`.** Its own, because the book's workspaces pin one
compiler and have other rules. In the same repository, because the book quotes
the source of the crate, and a change to one must show up in the tests of the
other. The lock file is not for the users of a library, whose own lock file
decides. It is for us: the same commit gives the same test.

One trace of the book remains in the source: comments such as `// ANCHOR: bind`,
which mark the regions that these chapters include. They are in the uploaded
files too. We considered removing them during packaging, and decided that the
published source should be the tested source, byte for byte. A comment harms
nobody.

## What is in the box

What does `cargo publish` upload? By default, everything in the package's folder
that Git does not ignore. That is easy to get wrong in both directions: a
forgotten recording of 80 megabytes, or a missing license.

**Decision 39: the manifest lists what is included.** The `include` list names
the source, the tests, the examples and the documents. A new file in the folder
is *not* uploaded until someone decides that it should be. The tests are part of
it, because others run them: some Linux distributions, and the Rust project
itself, which tries new compilers on published crates. `check.sh`, the firmware
and `CONTRIBUTING.md` are not: they are for people who work on the repository.

Do not trust the list. Ask Cargo, for both packages:

```sh
cargo package --list -p tupled-macros
cargo package --list -p tupled
```

```text
.cargo_vcs_info.json
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
README.md
src/attributes.rs
src/expand.rs
src/lib.rs
src/parse.rs
src/tokens.rs
---
.cargo_vcs_info.json
CHANGELOG.md
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
README.md
examples/bot.rs
examples/call_syntax.rs
examples/no_alloc.rs
examples/shapes.rs
src/endpoint.rs
src/function.rs
src/handler.rs
src/lib.rs
src/macros.rs
src/nightly.rs
src/rejected.rs
src/set.rs
tests/alloc.rs
tests/handlers.rs
tests/methods.rs
tests/nightly.rs
tests/sets.rs
```

Four of these files need a word. `Cargo.toml` is a normalized version that Cargo
writes, and `Cargo.toml.orig` is what we wrote. `Cargo.lock` is generated for
the package, and `.cargo_vcs_info.json` records the commit, so that anyone can
compare the upload with the repository.

Both packages have the two license files. **Decision 40: MIT or Apache-2.0, at
the user's choice, with both texts in both packages.** It is the license of Rust
itself and of most crates, and so it raises no questions. The texts are copied
into `macros/`, since a package cannot contain a file from outside its folder,
and the MIT license requires that its text accompanies the code.

## Documentation that cannot lie

A visitor sees the README on crates.io, and then the front page on docs.rs.
These are two places for one text, and usually it exists twice, and one copy is
out of date.

**Decision 41: the README is the front page of the documentation, and its
examples are tests.** The first line of `lib.rs` is

```rust
#![doc = include_str!("../README.md")]
```

It makes the README the documentation of the crate. Then rustdoc does with it
what it does with all documentation: it compiles and runs every Rust block in
it. Rename a method and forget the README, and the tests fail. The price is that
the README cannot use rustdoc's links to items, because GitHub and crates.io
would not understand them.

Every public item has an example, and all of them are tests. The lint
`missing_docs` makes this partly mechanical. **Decision 42: the lints
`missing_docs` and `unreachable_pub` are on, and warnings are errors in the
check script.** The second one reports items that are `pub` and cannot be
reached from outside. In a library, a stray `pub` is either a mistake or, worse,
not a mistake that anybody made on purpose. The lints are not set to `deny` in
the source: a future compiler may find something new, and that must not break a
build.

**Decision 43: docs.rs builds with all features.** It takes a table in the
manifest:

```toml
[package.metadata.docs.rs]
all-features = true
```

docs.rs uses a nightly compiler and sets `cfg(docsrs)`. Under that condition, `lib.rs` turns on the unstable
feature `doc_cfg` of rustdoc, and the page of `boxed` then says "Available on crate feature `alloc` only", without any work on our part. We
build the documentation in the same way in the step `nightly` of the script,
because a failed build on docs.rs is seen only after the release.

### Programs that must not compile

Half of this crate's value is in what it rejects. The book has a harness for
that: files that must fail, with the exact diagnostics. Should the crate have
it?

**Decision 44: the crate tests *that* a program is rejected, and the book tests
*how*.** The text of a diagnostic belongs to the compiler and changes with it.
The crate is tested with three compilers, so exact texts would fail in at least
one of them. What remains is a documentation test with `compile_fail`. There is
a module for them, `src/rejected.rs`, which exists only while rustdoc collects
tests:

```rust
/// An argument that is not an extractor.
///
/// ```compile_fail,E0277
/// struct Ctx;
/// impl tupled::Context for Ctx {
///     type Output = u8;
/// }
/// fn handler(_: std::rc::Rc<u8>) -> u8 {
///     0
/// }
/// tupled::bind::<Ctx, _, _>(handler);
/// ```
///
/// The same program with an argument less compiles:
///
/// ```
/// struct Ctx;
/// impl tupled::Context for Ctx {
///     type Output = u8;
/// }
/// fn handler() -> u8 {
///     0
/// }
/// tupled::bind::<Ctx, _, _>(handler);
/// ```
pub struct NotAnExtractor;
```

Notice the second program. A test that expects a failure passes for *any*
failure: a typing error, a renamed import. The twin is the same program without
the mistake, and it must compile.

The code `E0277` in the first line looks like a safeguard against this, and it
fooled us. We had a test for `call!(area("a circle"))` with a set of one clause.
It said `compile_fail,E0277`, and it passed. With the nightly compiler it
failed: the actual error was E0308. Two things came together. On stable, rustdoc
*ignores* the error code and only checks that compilation fails. And with a
single clause the compiler does not search: it takes the types of the one
candidate and reports a mismatch (Chapter 12). With two clauses, the error is
the one that we meant. So a `compile_fail` test with a code is worth something
only if someone runs it on nightly, and our script does.

The usual tool for this purpose is the crate `trybuild`, which compares complete
diagnostics. It is a good choice if you test with one compiler, and it would
have been our only dependency.

## What we promise

A published version is a promise, and so is the next number. Cargo updates 0.1.0
to 0.1.1 without asking anyone. What may be in 0.1.1?

Removing or renaming a public item is breaking, obviously. For a library made of
traits, the interesting cases are *additions*. Let us take a kind one. Users ask
for `Option<T>` as an extractor, which Chapter 22 left out, and we add it. Here
is a program that worked before (`code/compile_fail/ch24_semver_new_impl.rs`).
Its author needed an optional number and wrote the impl for their own context:

```rust
/// Stands for a program that compiled with the version before.
pub mod program {
    use super::tupled::{Context, FromContext};

    pub struct Line(Option<u32>);
    impl Context for Line {
        type Output = String;
    }

    impl FromContext<Line> for u32 {
        fn from_context(line: &mut Line) -> Result<Self, String> {
            line.0.take().ok_or("no number".to_string())
        }
    }
    impl FromContext<Line> for Option<u32> {
        fn from_context(line: &mut Line) -> Result<Self, String> {
            Ok(line.0.take())
        }
    }
}
```

And here is our next version, with one impl more:

```rust
/// Stands for the next version of `tupled`, with one impl more.
pub mod tupled {
    pub trait Context {
        type Output;
    }
    pub trait FromContext<C: Context>: Sized {
        fn from_context(ctx: &mut C) -> Result<Self, C::Output>;
    }

    // New: an extractor may be absent.
    impl<C: Context, T: FromContext<C>> FromContext<C> for Option<T> {
        fn from_context(ctx: &mut C) -> Result<Self, C::Output> {
            Ok(T::from_context(ctx).ok())
        }
    }
}
```

Is this a compatible change? Nothing was removed.

```text
error[E0119]: conflicting implementations of trait `FromContext<Line>` for type `Option<u32>`
  --> compile_fail/ch24_semver_new_impl.rs:38:5
   |
15 |     impl<C: Context, T: FromContext<C>> FromContext<C> for Option<T> {
   |     ---------------------------------------------------------------- first implementation here
...
38 |     impl FromContext<Line> for Option<u32> {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation for `Option<u32>`
```

The user's program is broken by a gift. The orphan rule allowed their impl,
because the context is their type. The two overlap because `u32`
is an extractor for this context too. We cannot know who has written such a pair. Chapter 6
told this story from the side of coherence: a blanket impl claims all types at
once, including those that others have already claimed. Now it is a question of
version numbers.

**Decision 45: the policy is written down, and the open traits are the dangerous
part.** This is what follows for `tupled`:

| Change | Compatible? |
|---|---|
| a new function, type or trait | yes |
| a new method on a sealed trait (`Function`, `Handler`) | yes, if it takes `&self` and has no type parameters: nobody else implements the trait, but some use `dyn Function` |
| a new *required* method on an open trait | no: every implementor lacks it |
| a new blanket impl of an open trait | no: it may overlap with a user's impl |
| `Sync` as a supertrait of `Endpoint` | no: some endpoints are not |
| more than 16 arguments | strictly, no: a user may have an impl for a larger tuple |
| a new feature, off by default | yes |
| removing a feature, or needing `std` | no |
| a higher `rust-version` | treated as a minor release: 0.2.0 |
| anything behind `nightly` | not covered |
| the wording of an error message | yes |

The second and third lines show what the seal of Decision 15 bought. And the
fourth explains Decision 10 again: whether `Option<T>` should be an extractor is
a question that is much cheaper to answer *before* the first release. In 0.x, a
"minor release" changes the second number, which Cargo treats as incompatible.
So nobody gets a higher minimum version of Rust from a plain `cargo update`.

After the first release there is something to compare with, and
`cargo-semver-checks` can find many breaking changes by comparing the public
interfaces of two versions. It does not know whether a new blanket impl overlaps
with an impl that it cannot see. Neither do we. That is why the rule is strict.

The changelog, `code/tupled/CHANGELOG.md`, is where users find out. It is
written by hand, for them: what changed, and what they must do. A list of
commits answers a different question.

## Contributors, human and otherwise

A public repository is an invitation, and it helps to say what you are inviting. The
crate has a file `CONTRIBUTING.md` for this, which answers three questions: how do I
check my change, what fits into this crate, and what are the rules?

**Decision 46: the scope is written down before anyone asks.** "Routers,
extractors for a particular kind of context, and async runtimes belong in crates
that use this one." It is friendlier to read this before writing a pull request
than after. The other rules are the decisions of these chapters in the form of
instructions: no `unsafe`, nothing from `std`, features only add, a new blanket
impl waits for a breaking release.

There is one more thing that contributors and users should know about a project
today:

```text
## AI in this project

AI has had a significant role in the development of this crate. Claude, Anthropic's
AI model, worked with the maintainer on its design, code, tests and documentation.
The maintainer reviews what goes in and is responsible for it.

**AI-assisted contributions are welcome**, under the same rules as any others:

- You understand the change and can answer questions about it in review.
- You have run `./check.sh`. Code that looks right and was not compiled is the most
  common problem with generated patches.
- Claims about the compiler, about Rust versions or about other crates are checked,
  with a test or a link.
- You have the right to submit the code under the license of the project.

You may say in the pull request that you used an AI tool, and how. It helps the
review, it is not required, and it does not count against the change.
```

**Decision 47: say openly that AI had a significant role, and welcome
contributions made with its help.** Claude, an AI model by Anthropic, worked on
the design, the code, the tests and the documentation of this crate. We say so
for two reasons. The first is that users may want to know how the code they
depend on came about, and should not have to guess. The second is fairness: a
project that was built with such help cannot reasonably refuse it from others.

The rules under it are not special rules for AI. *Understand the change. Run the
checks. Verify claims. Have the right to submit it.* They would be good rules in
1995. What has changed is that plausible code is now cheap, and so the evidence
matters more than ever: a script that anyone can run, tests for what must be
rejected, a firmware that is built for a real processor. The bugs in this part of
the book were found that way. `Arc` on a processor without atomics, the test that
passed for the wrong reason, the diagnostic that pointed at the attribute instead
of the clause, the method named `r#match`: each of them looked right, and each was
found by running something.

## The dry run

All checks can be done on the package itself, not only on the folder:

```sh
cargo publish --workspace --dry-run
```

This does everything except the upload. Cargo packs both crates, in the right
order, unpacks them into a temporary folder and builds each from the unpacked
files. A file that is missing from `include` fails here. For `tupled`, it uses
the freshly packed `tupled-macros` instead of asking crates.io for a version that
is not there yet. The member `bare-metal` is skipped, because its manifest says
`publish = false`.

Cargo refuses if there are uncommitted changes, and it is right: the upload
records a commit. The script passes `--allow-dirty`, because you want to run it
while you work. For the real release, leave it out.

### The checklist

Everything so far can be done as often as you like. What follows happens once, and
when it happens is for a person to decide. In order:

1. **Is the name still free?** Search for `tupled` on crates.io.
2. **Read the documentation once as a stranger**:
   `cargo +nightly doc --open --all-features`. After the release, the names are
   fixed.
3. **Give the crate to someone who has not seen it.** Ask them to break it, not to
   approve it.
4. **Date the changelog.** `[Unreleased]` becomes `[0.1.0]` with the date of the
   release.
5. **Run `./check.sh`** on the commit that will be released, and wait for the
   CI.
6. **Get a token.** Log in to crates.io with a GitHub account, confirm an email
   address, and create an API token with a short lifetime. The scope `publish-new`
   is for a crate that does not exist yet, and `publish-update` for a new version of
   one that does. If you restrict the token to certain crates, name both packages.
   `cargo login` stores it.
7. **Publish.** Without `--allow-dirty`:

   ```sh
   cargo publish --workspace
   ```

8. **Tag the commit**, for example `tupled-v0.1.0`. The name of the crate is
   part of the tag, because the repository also contains a book.
9. **Look at the results**: the page on crates.io, the build on docs.rs, and a
   new project with `cargo add tupled` that runs the first example of the
   README.

**Decision 48: the first releases are made by hand, and later ones by trusted
publishing.** With trusted publishing, a workflow on GitHub proves its identity
to crates.io and gets a token that is valid for thirty minutes. No secret is
stored anywhere, so none can leak. It must be configured for a crate that
already exists, and therefore the first version needs an ordinary token.
Afterwards, delete the token with `cargo logout` and on crates.io.

The workflow is `.github/workflows/release.yml`. It starts when a tag such as
`tupled-v0.2.1` is pushed. A first job runs `check.sh` once more. It also refuses a tag
that does not match the version, a changelog without a date, and a commit that is not on
`main`. Then this job publishes:

```yaml
publish:
  name: Publish
  needs: check
  runs-on: ubuntu-latest
  environment: release
  permissions:
    contents: read
    id-token: write
  steps:
    # v7.0.1 and v1.0.6
    - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
    - uses: rust-lang/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9
      id: auth
    - run: cargo publish --workspace
      env:
        CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}
```

`id-token: write` allows a job to prove its identity, and only this job has it. The one
that runs the tests does not. The environment `release` belongs to the settings of the
repository on GitHub. There it can be restricted to certain tags, and made to wait until
a person approves the job. So line 7 of the checklist is still a decision, and no longer
a command. Create the environment first: GitHub adds a missing one by itself, and that one
waits for nobody. On crates.io, each of the two packages has to name the repository, the
file of the workflow and the environment. This is in the settings of the crate, and not
in those of your account. The token is then valid for both.

The two actions are named by the hash of a commit. A name such as `v1` can be moved to
other code later, and in this job the code of an action could publish our crate.

With the workflow, the tag comes before the upload, and lines 6 and 7 are done by
GitHub. The other lines stay.

### How it went

`tupled` 0.1.0 has been on crates.io since 24 December 2026. The list above looks
like a formality, and three of its lines were not.

*The review.* All checks were green, and we had read the code several times. A
reviewer who saw the crate for the first time found that a private overloaded method
could be called from outside, through its hidden trait (Chapter 22). No test had
asked that question, because we had not. That is why line 3 is in the list: whoever
wrote the code tests what they thought of.

The same review found four smaller things: a lost `#[must_use]`, one too many, a lint
level that did not reach the clauses, and a `Function` that could not be used with
`dyn` (Chapter 22). None of them was a hole, and all could be corrected in a
compatible version. So they did not hold up the release. The private method could not
wait. To close that hole later would have broken every program that had come to rely on
it.

*The token.* The first upload was refused with "403 Forbidden: authentication
failed". A login from an earlier time was still stored, and crates.io no longer
accepted it. The dry run does not notice such a thing, because it never talks to
crates.io about you.

*The upload.* On the second attempt, `tupled-macros` went through, and `tupled` was
answered with "500 Internal Server Error". Publishing two packages is two uploads,
and not one that succeeds or fails as a whole. Do not repeat a failed upload
blindly. First look at what crates.io has: the macro crate was there, the library
was not. So we published only what was missing:

```sh
cargo publish -p tupled
```

Between the two uploads, the macro crate was on crates.io without its library, for a
few minutes. That did no harm: nobody is told to depend on it. The other order is
not possible, because crates.io refuses a crate whose dependencies it does not know.

Then came the last line of the list. A new project with `cargo add tupled` ran the
examples of the README, with the current compiler and with Rust 1.85, and the
firmware of Chapter 23 was built for its microcontroller from the published crate.

### The next version

The four smaller things were to become 0.1.1. All checks were green again, and again
somebody who had not seen the change was asked to break it, this time with one question
first: is there a program that compiles with 0.1.0, and not with this? There was. A
clause with two conditions, the second of which only a nightly compiler knows, had become
an error (Chapter 22). Nobody would have asked for that update. Cargo would have brought
it.

The reviewer did not only think about it. They generated more than five hundred small
programs, one for each attribute in each position, and compiled every one with both
versions. For a macro, this is the best test we know: the old version says what the new
one must not break, and nobody has to write down the expected results.

We corrected it, and the second round found something worse. A method may have only one
`#[must_use]`, so for the second clause that has one, the macro needs to know when the
first is *not* there. We had multiplied the cases of all its conditions. Four attributes
on a single clause were enough to fill the memory of the computer. The macro now builds a
tree of decisions, in which conditions that repeat or contradict each other disappear. It
gives up beyond a thousand cases, and the documentation says what happens then.

A tree needs a better test than examples. For this release, a script wrote clauses with
random conditions, expanded them for every combination of four features, and compared
the result with a calculation that shares no code with the macro. In 950 programs there
was no difference.

The number changed as well. While we corrected the correction, the minimum version of
Rust went up (Chapter 23), and by the table above that is a minor release. So the version
after 0.1.0 is 0.2.0.

It was released on the same day as 0.1.0, and still by hand: trusted publishing has to be
set up, and that had not been done. The token was in the way once more. crates.io
answered "403 Forbidden: this token does not have the required permissions": a token that
may only publish new crates cannot update an existing one, which is why line 6 names both
scopes. Nothing had been uploaded yet, and with a new token both packages went through.

This time the last line of the list had something new to show. In a project that declares
`rust-version = "1.85"`, `cargo add tupled` chose version 0.1.0 and said why: 0.2.0
requires Rust 1.94. So the higher minimum of Chapter 23 does not break such a project.

### What was left open

Version 0.2.0 went out with four points on a list. None of them gave a program a wrong
meaning, so they did not hold up the release. Version 0.2.1 is about that list. Trusted
publishing was one point, and the methods that come from the caller of a `macro_rules!`
macro were another (Chapter 22). The other two concern the conditions once more.

*The compile time.* The tree of decisions was right, but we wrote it down as a list: one
attribute for each path through the tree, with all conditions of the path. The paths have
most of their conditions in common, so the list grows much faster than the tree. A block
with 400 clauses, each with a `#[cfg(..)]`, a `#[must_use]`, a `#[track_caller]` and three
lines of documentation, took 13 seconds to compile. Now the expansion has the shape of
the tree. A condition is written once for everything that depends on it, as in
`cfg_attr(not(a), cfg_attr(b, ..), cfg_attr(not(b), ..))`. The same block takes 0.2
seconds.

**Decision 49: the expansion has a limit, and beyond it a simpler result.** A clause with
several conditions can double the tree, and no notation helps against that. The macro
therefore counts the conditions it looks at and the attributes it writes, and stops at
262,144. Beyond it, `#[must_use]` and the documentation stay on the method even without
their clause, as in 0.1.0. The documentation of the macro says so. An error would be more
honest, but it would reject a correct program because of its documentation.

Our first limit counted only what was written. The reviewer of this version found blocks
that write little and look at much: a thousand clauses that are missing for the same
reason, and sixteen more with two conditions each, kept the compiler busy for more than
half a minute. A limit has to count the work, and not the result. With the present one,
the same block takes about a second.

*The error messages.* An invalid condition was reported twice. Chapter 22 shows the
mistake and the single message that is left.

**Decision 50: the macro repeats only conditions that it knows.** These are a name, a
name with a text, `all`, `any` and `not`, and the two that are unstable today,
`target(..)` and `version(..)`. If Rust gets another one, the macro will take it for a
mistake until we add it. The clause itself will work, and only the attributes on the
method will be those of 0.1.0. We could have accepted every name instead. That would help
with conditions that do not exist yet, at the expense of everyone who writes
`feature("std")` today.

The script with the random conditions could be used again as it was, because it knows
only what the compiler should see in the end, and not how the macro writes it. In 1,150
new programs it found no difference.

Version 0.2.1 was the first to be released by the workflow. The tag started it, the checks
ran once more, and then the job waited until a person had approved it. Both packages were
uploaded within a few seconds, and at the end the action gave its token back. It was the
first of our releases without a failed upload. A forgotten or a wrong token can no longer
stop one. An error of the server between the two uploads still can, and
then the second package has to be published by hand, as it was for 0.1.0.

One point was still open after this release. If two clauses had a `#[must_use]`, the macro
could drop the condition of one of them, and with it the warning about a misspelled name
(Chapter 22).

**Decision 51: the compiler checks every condition of a clause, as on any other method.**
We could have added all conditions to the attributes of the method. But there each of them
can double the tree of Decision 49. An empty constant for each clause, in the body of the
method, costs one item.

That was our second attempt. In the first, the conditions stayed on the clause, and the
clause becomes an impl *outside* of the user's block. All checks were green, and only the
review was left. The reviewer, who had not seen the change before, wrote a block with
`#[expect(unexpected_cfgs)]`, for a condition that is only set in some builds. The
`expect` does not reach the impl. The author would have got a warning that they had
answered already, and an error if their project does not allow warnings. The body of the
method is inside of the block, where all of its lint levels hold. For generated code, the
place is part of the meaning.

The correction has a price. Is there a program that compiles with the old version, and not
with the new one? This time there is. A condition can be unstable, such as
`version("1.94")`, or malformed, such as `true = "x"`. If the macro dropped it, 0.2.1
compiles on stable Rust, because the compiler never sees the condition. Now it is an
error, as it would be on a method that has nothing to do with our macro. We accept that:
the program was never valid, and only our mistake hid it. So this is a correction, and not
a breaking change. It is all that version 0.2.2 contains, and the changelog names the
price.

### When something is wrong anyway

A broken version is *yanked*: `cargo yank --version 0.1.0`. New projects will
not choose it, and existing lock files continue to work. Nothing is deleted. So
a password in an uploaded file must be changed immediately; yanking does not
help. Then publish a fixed version under the next number.

A whole crate can be deleted by its owner during the first 72 hours, and after
that only under narrow conditions: few downloads, a single owner, and no other
crate that depends on it. Think of a release as permanent, and you will not need
any of this.

## Every decision, in one place

The numbers point to the chapter where the decision is explained: 1 to 21 are in
Chapter 22, 22 to 33 in Chapter 23, and the rest in this one. If you prepare a
crate of your own, read the last column first. Each entry is a road that is
right for somebody.

### What the crate is, and its traits

| No. | Decision | Main reason | Instead of |
|---|---|---|---|
| 1 | handlers and overload sets, in one crate | one mechanism; the gap we found | two crates |
| 2 | no router, no extractors, no `all_tuples!` | other people's decisions; less to maintain | a framework |
| 3 | generic traits, defined once | crates can share extractors | `extractor_framework!` |
| 4 | `Context` with an associated `Output` | nothing left to infer | a second type parameter |
| 5 | `Function` and `FromContext` for tuples | the compiler names the bad argument | one impl with all bounds |
| 6 | 16 arguments, tuples nest | axum's number; the limit is not a wall | a configurable limit |
| 7 | a failed extraction is an `Output` | fewer types and bounds | a rejection type |
| 8 | `&mut C`, from left to right | one extractor trait, no marker | a special last argument |
| 9 | extracted values do not borrow from the context | traits that are easy to implement | generic associated types |
| 10 | `Result<T, _>` is an extractor, `Option<T>` is not | `Option` hides why it failed | both |
| 11 | handlers are `Fn` | no clones; they work in a `static` | `FnOnce + Clone` |
| 12 | results convert with `Into` | everyone knows it | our own `IntoResponse` |
| 13 | the method is named `handle` | `call` finds the unstable `Fn::call` | `call` |
| 14 | `Endpoint` and a function `bind` | a type without the tag | a method on every closure |
| 15 | seal `Function` and `Handler` only | inference and freedom to change | all open, or all sealed |
| 16 | seal with an unnameable return type, on a method with `&self` | a blanket impl defeats a supertrait; `dyn` works | `private::Sealed` |
| 17 | no async support; a future as output | no overlap, no opinion on `Send` | a second impl and a marker |

### Overload sets and macros

| No. | Decision | Main reason | Instead of |
|---|---|---|---|
| 18 | a set is a constant of type `Set<S>` | our type can get our impls | a unit struct |
| 19 | `call!`, for every form of a call | readable to strangers | `ov!` |
| 20 | macro errors at the user's code | nobody should read generated code | errors in the expansion |
| 21 | no dependencies, `syn` included | build time for users | a complete parser |

### Environments

| No. | Decision | Main reason | Instead of |
|---|---|---|---|
| 22 | always `no_std`, no `std` feature | it would add nothing | an empty feature |
| 23 | `forbid(unsafe_code)` in the library | not needed; easy to audit | a lint for the whole package |
| 24 | `bind` is `const` and does not allocate | tables without a heap | boxes as the foundation |
| 25 | feature `alloc`, on by default | the first example must work | off by default |
| 26 | `BoxEndpoint` is `Send + Sync` | errors at the handler | an alias without bounds |
| 27 | `Arc` follows `target_has_atomic` | the hardware is not a choice | a feature `arc` |
| 28 | a bare-metal user, built for a real target | tests on a computer prove nothing | `--no-default-features` alone |
| 29 | features only add | Cargo merges them | features that switch |
| 30 | feature `macros`, on by default | build time is a matter of taste | always on |
| 31 | feature `nightly`, exempt from promises | stable users are not affected | detecting the compiler |
| 32 | Rust 1.94, tested; a raise is a minor release | the oldest with all that the code uses | 1.85, at the price of longer code; 1.101, which offers nothing we need |
| 33 | one script, which CI runs too | contributors can run it | commands in the CI file |

### The package

| No. | Decision | Main reason | Instead of |
|---|---|---|---|
| 34 | the name `tupled` | says how it works; was free | a name with "handler" |
| 35 | no redundant metadata | the Cargo book's advice | filling every field |
| 36 | version 0.1.0 | nobody has used it yet | 1.0.0 |
| 37 | two packages, exact version between them | they are one design | an ordinary requirement |
| 38 | own workspace, in the book's repository | the book tests what it quotes | a separate repository |
| 39 | an `include` list | nothing is uploaded by accident | an `exclude` list |
| 40 | MIT or Apache-2.0, texts in both packages | what Rust projects use | one license |
| 41 | the README is the documentation, and tested | one text that cannot be out of date | two texts |
| 42 | lints as warnings, errors only in checks | a new compiler must not break builds | `deny` in the source |
| 43 | docs.rs with all features | users see everything there is | default features |
| 44 | rejected programs as documentation tests | works with three compilers | `trybuild` |
| 45 | a written policy; blanket impls are breaking | users may have written the same impl | deciding each time |
| 46 | a written scope | a "no" before the work | a "no" after the work |
| 47 | AI's role is stated, its use welcome | openness and fairness | silence |
| 48 | first releases by hand, then trusted publishing | no stored secrets | a permanent token |
| 49 | a limit for the expansion of `#[overloads]` | no block may stop a build | an error, or no limit |
| 50 | only known conditions are repeated | one error for one mistake | accepting every name |
| 51 | every condition of a clause is checked | a misspelled name should be reported | dropping what the method does not need |

Fifty-one decisions, for a crate with fewer than fourteen hundred lines of code.
None of them is about how the mechanism works. You knew that at the end of
Chapter 7. They are about the people on the other side of the interface, and
that is the difference between a lesson and a library.

## Common confusions

- **"I can fix it after publishing."** You can publish another version. The one
  that you uploaded stays as it is, and some lock files will contain it for
  years.
- **"Yanking removes the code."** It removes the version from consideration for
  new projects. The files can still be downloaded.
- **"Adding something is never a breaking change."** Adding an impl to a trait
  that others implement can be. So can adding a required method.
- **"The macro crate is an implementation detail, so its version does not
  matter."** Cargo treats it like any other crate, and may combine versions that
  you never tested. The exact requirement prevents it.
- **"`compile_fail,E0277` checks for E0277."** Only on nightly. On stable it
  checks that *something* is wrong.

## Summary

- A manifest needs a description and a license. Leave out what repeats something
  else.
- A procedural macro is a second package. Re-export it, require exactly the
  matching version, and use a development dependency without a version where the
  two need each other.
- `include` decides what is uploaded, and `cargo package --list` shows it.
- With `include_str!("../README.md")`, the README is documented, compiled and
  run.
- Test that wrong programs are rejected. Give each a twin that compiles, and
  check the error codes on nightly.
- For a library of traits, new blanket impls and new required methods are the
  breaking changes that surprise. Sealed traits are the ones you can still
  change.
- Write down the scope, the rules, and how the crate came about, including the
  part that AI had in it.
- `cargo publish --workspace --dry-run` does everything except the upload. The
  first release needs a token and a person; trusted publishing needs no stored token.
- Before the release, let someone read the crate who has not seen it. If an upload
  fails, look at what crates.io has before you try again.

## Exercises

1. **Which number?** The current version is 0.1.3. Which version is next if you
   (a) add a method with a default body to `Endpoint`; (b) add a public type
   `Nothing` and implement `FromContext<C>` for it, for every `C`; (c) implement
   `FromContext<C>` for `core::time::Duration`; (d) fix a wrong word in an
   `on_unimplemented` message; (e) let handlers have 17 arguments?
   *Hint:* for each new impl, ask whether a user could already have written it.
   For (e), the context is *their* type.
2. **What would be uploaded?** Remove the `include` list from
   `code/tupled/Cargo.toml` and run
   `cargo package --list -p tupled --allow-dirty`. Which files are new? Why are
   those of `macros/` and `bare-metal/` still missing? Restore the list
   afterwards.
   *Hint:* each of these two folders has a file that the others do not have.
3. **A test for the wrong reason.** Reduce the set in the documentation test
   `NoClause` in `code/tupled/src/rejected.rs` to one clause. What do
   `cargo test --doc` and `cargo +nightly test --doc` say? Restore it
   afterwards.
   *Hint:* what does the compiler do when only one impl can match?
4. **Loosen the pin.** Remove the equals sign from the version in the dependency on
   `tupled-macros`. Describe a sequence of two releases after which a user's
   build fails, although both releases passed all tests.
   *Hint:* the user updates one of the two crates.
5. **Your own list.** Take a crate or a module of yours that somebody else could
   use. Write its table of decisions, with the last column. Which of them would
   you make differently today?
   *Hint:* begin with the traits that others may implement.
