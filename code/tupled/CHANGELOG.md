# Changelog

All notable changes to `tupled` are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow
[Semantic Versioning](https://semver.org/). The feature `nightly` is exempt.

## [0.2.2] - 2026-12-25

### Fixed

- `#[overloads]`: the compiler checks the conditions of a clause as those of any other
  method. A misspelled one in a `#[cfg_attr(..)]` gave no warning if its attribute was a
  `must_use` and another clause provided that of the method, or if a `#[cfg(..)]` after it
  removed the clause. If such a condition is unstable or malformed, there is now an error.

## [0.2.1] - 2026-12-24

### Fixed

- `#[overloads]`: clauses can come from the caller of a `macro_rules!` macro, as `$i:item`
  or as single tokens. They were an error if they used `self`, or were not recognized as
  clauses.
- `#[overloads]`: an invalid condition in a `#[cfg(..)]` or `#[cfg_attr(..)]` is reported
  once, where it was written.
- `#[overloads]`: hundreds of clauses with a `#[cfg(..)]`, or long documentation on a clause
  with many conditions, no longer take seconds or minutes to compile. The limit beyond
  which attributes of a removed clause may stay on the method is higher in most cases.

## [0.2.0] - 2026-12-24

### Changed

- The minimum supported Rust version is 1.94. It was 1.85.

### Added

- `Function` and `Handler` can be used as trait objects: `dyn Function<(u8,), Output =
  u8>`.

### Fixed

- `#[overloads]`: `#[cfg_attr(..)]` on a clause works for `must_use`, `track_caller`, `cfg`
  and texts of documentation. `must_use` in one was lost, and a `cfg` in one that removed
  the clause was an error.
- `#[overloads]`: a clause that a `#[cfg(..)]` removes no longer leaves its
  `#[must_use]`, `#[track_caller]` and documentation on the method.
- `#[overloads]`: lint levels written inside of the block, such as `#![allow(..)]`, reach
  the clauses. A `#![deny(..)]` there can report problems that it missed before.

## [0.1.0] - 2026-12-24

The first release.

### Added

- `Context`, `FromContext`, `Function` and `Handler`: functions of up to 16
  arguments, extracted from a context of your own.
- `Endpoint` and `bind`: handlers behind one type, without allocation.
- `boxed` and `BoxEndpoint`, with the feature `alloc`.
- `Overload`, `Set`, `overload!` and `call!`: named overload sets.
- `#[overloads]`, with the feature `macros`: overloaded methods.
- Call syntax for overload sets, with the feature `nightly`.
