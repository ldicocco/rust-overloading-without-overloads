# Changelog

All notable changes to `tupled` are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow
[Semantic Versioning](https://semver.org/). The feature `nightly` is exempt.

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
