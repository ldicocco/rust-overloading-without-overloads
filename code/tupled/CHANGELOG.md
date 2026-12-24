# Changelog

All notable changes to `tupled` are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow
[Semantic Versioning](https://semver.org/). The feature `nightly` is exempt.

## [Unreleased]

Version 0.1.1.

### Added

- `Function` and `Handler` can be used as trait objects: `dyn Function<(u8,), Output =
  u8>`.

### Fixed

- `#[overloads]`: attributes inside of a `#[cfg_attr(..)]` on a clause are treated like
  others. `#[cfg_attr(.., must_use)]` was lost, and `#[cfg_attr(.., cfg(..))]` was an
  error.
- `#[overloads]`: a clause that a `#[cfg(..)]` removes no longer leaves its
  `#[must_use]`, `#[track_caller]` and documentation on the method.
- `#[overloads]`: lint levels written inside of the block, `#![allow(..)]`, reach the
  clauses.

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
