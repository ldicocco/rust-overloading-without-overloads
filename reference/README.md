# Reference material

This directory keeps the original study that the book grew out of. It is not
built, verified or maintained; it is here so that the history of the material
stays available.

- `overloading-without-overloads-v0.pdf` — the original 28-page paper,
  *Overloading Without Overloads: How Axum and Bevy Fake Function Overloading in
  Rust* (7 October 2026), written for rustc 1.75 and edition 2021, against
  axum 0.7.9 and Bevy 0.14–0.17.
- `overload-lab-v0.zip` — the archive distributed with the PDF, unchanged: the
  paper's LaTeX sources (`paper/`), its example programs (`examples/`, with
  their captured output in `outputs/`), its library (`src/lib.rs`) and
  procedural macros (`macros/`), and its compile-fail program.

The book reworks all of this material for Rust 1.100, edition 2024, axum 0.8.9
and Bevy 0.20.0. The miniature axum and Bevy of the paper became the libraries
`code/crates/mini-axum` and `code/crates/mini-bevy`; its `overload!`,
`extractor_framework!` and procedural macros became `code/crates/overload-lab`
and `code/crates/overload-macros`, and the `#[overload]` attribute that the
paper only sketched was implemented (as `#[overloads]`).

## License

The same licenses as the rest of the repository apply (see the License section
of the top-level `README.md`). The text, meaning the LaTeX sources
(`paper/*.tex` in the archive) and `overloading-without-overloads-v0.pdf`, is
licensed under CC BY-NC-SA 4.0 (`book/LICENSE`). The programs, library, macros,
captured outputs and compile-fail program in the archive are available
under either the MIT license or the Apache License 2.0, at your option
(`LICENSE-MIT`, `LICENSE-APACHE`).
