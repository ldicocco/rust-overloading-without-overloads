# Contributing to tupled

Thank you for your interest. Bug reports, documentation fixes, questions and pull
requests are all welcome.

<!-- ANCHOR: ai -->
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
<!-- ANCHOR_END: ai -->

## Checking a change

`check.sh` runs what the continuous integration runs. Without arguments it does
everything; with the name of a step, only that one.

```sh
./check.sh            # everything
./check.sh lint       # formatting, compiler warnings and documentation
./check.sh test       # tests, for every combination of features
./check.sh bare       # builds for a microcontroller, with and without alloc
./check.sh msrv       # the minimum supported Rust version
./check.sh nightly    # the feature `nightly`, and the documentation as on docs.rs
./check.sh package    # what would be uploaded to crates.io
```

The script tells you which `rustup` command is missing. It installs nothing.

## What fits, and what does not

Part VII of the book *Overloading Without Overloads*, in the same repository, lists
every design decision of the crate with its reason. If you disagree with one, that
list is the place to start.

The crate is small on purpose. Good additions make the existing traits work in more
places, or make an error message clearer. Routers, extractors for a particular kind
of context, and async runtimes belong in crates that use this one.

Some rules keep the promises of the README:

- No `unsafe` code, and nothing from `std` in `src/`. What needs a heap goes behind
  `alloc`, and what needs atomics behind `target_has_atomic`.
- Features only add. Code that compiles with fewer features compiles with more.
- A new public item has documentation with an example, a test and a line in
  `CHANGELOG.md`.
- A new blanket impl, or a new required method of an open trait (`Context`,
  `FromContext`, `Endpoint`, `Overload`), breaks users and waits for the next
  breaking release.

## Releasing

For the maintainer. A tag starts the workflow `release.yml`, which checks the crate again
and publishes both packages by trusted publishing, without a stored token.

1. Set the version in `Cargo.toml`, twice: `version`, and the exact version that `tupled`
   requires of `tupled-macros`.
2. In `CHANGELOG.md`, replace `[Unreleased]` with the version and the date.
3. Run `./check.sh`, merge into `main`, and wait for the continuous integration.
4. Tag that commit and push the tag, with the new version for `X.Y.Z`:
   `git tag tupled-vX.Y.Z`, then `git push origin tupled-vX.Y.Z`.
5. Approve the job `Publish` on GitHub.

If only `tupled-macros` was uploaded, the workflow cannot be repeated, because that
version exists now. Publish the other package by hand with `cargo publish -p tupled`. This
one case needs a token of your own, with the scope `publish-update`.

Trusted publishing has to be set up once, in this order:

1. On GitHub, create the environment `release` with a required reviewer and a rule that
   admits only tags named `tupled-v*`. If it does not exist, GitHub creates it when the
   workflow first runs, and then nobody is asked for approval.
2. On crates.io, add a trusted publisher to each of the two packages, with this repository,
   the workflow `release.yml` and the environment `release`. The form is on the page of the
   crate, under Settings and Trusted Publishing, and not in the settings of the account.

## License

Unless you state otherwise, a contribution you submit is licensed as the project is,
MIT or Apache-2.0 at the user's option, without additional terms.
