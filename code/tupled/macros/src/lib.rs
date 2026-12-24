//! The `#[overloads]` attribute of the [`tupled`](https://docs.rs/tupled) crate.
//!
//! Depend on `tupled`, which re-exports the attribute, and not on this crate: it is
//! an implementation detail, and its version is tied to that of `tupled`.
//!
//! The macro is written with the compiler's own `proc_macro` crate only, so it adds
//! no dependencies to a build.

mod attributes;
mod expand;
mod parse;
mod tokens;

use proc_macro::TokenStream;

/// Overload the methods of an inherent `impl` block by their arguments.
///
/// Methods with the same name become clauses of one method, which takes its
/// arguments as a tuple:
///
/// ```
/// use tupled::{call, overloads};
///
/// struct Shape {
///     w: f64,
///     h: f64,
/// }
///
/// #[overloads]
/// impl Shape {
///     /// A square.
///     pub fn new(side: f64) -> Self {
///         Shape { w: side, h: side }
///     }
///     /// A rectangle.
///     pub fn new(w: f64, h: f64) -> Self {
///         Shape { w, h }
///     }
///     pub fn scale(&mut self, k: f64) {
///         self.scale((k, k));
///     }
///     pub fn scale(&mut self, kw: f64, kh: f64) {
///         self.w *= kw;
///         self.h *= kh;
///     }
///     pub fn area(&self) -> f64 {
///         self.w * self.h
///     }
/// }
///
/// let mut shape = Shape::new((1.0, 2.0));
/// shape.scale((3.0,));
/// call!(shape.scale(2.0, 0.5)); // the same, with the parentheses added for you
/// assert_eq!(shape.area(), 18.0);
/// ```
///
/// A method whose name appears once is left alone. An overloaded method is
/// documented with the documentation of all its clauses.
///
/// Attributes go where they have an effect, also those inside of a
/// `#[cfg_attr(..)]`. `#[cfg(..)]` works on a clause, and removes its documentation
/// with it. `#[must_use]` and `#[track_caller]` on one clause apply to the method, and
/// so to all of them. So does `#[doc(..)]` with a setting such as `hidden`, but not from
/// inside of a `#[cfg_attr(..)]`. `#[allow(..)]`, `#[warn(..)]` and `#[deny(..)]` work
/// on a clause and on the whole block, `#[expect(..)]` only on a clause.
///
/// # Limitations
///
/// - All clauses of a name have the same visibility, and the same receiver, such as
///   `&self`, `&mut self` or `self`, or none. The receiver cannot name a lifetime.
/// - A clause cannot be `const`, `async`, `unsafe` or `extern`, and it cannot be
///   deprecated on its own. Its arguments cannot have attributes.
/// - A clause cannot take or return an `impl Trait`, and cannot return a borrow of
///   `self`. It can return a borrow of an argument if it names the lifetime:
///   `fn first<'a>(&self, text: &'a str) -> &'a str`.
/// - Clauses may be generic, as long as no two of them can accept the same tuple, and
///   every type parameter appears in the type of an argument.
/// - A lifetime in the type of an argument must be visible, as in `Formatter<'_>`.
/// - Two methods with the same name are clauses, even if their `#[cfg(..)]`
///   attributes exclude each other.
/// - If the conditions of the clauses have very many combinations (tens of thousands, or a
///   thousand together with long documentation or a hundred clauses), `#[must_use]`,
///   `#[track_caller]` and documentation of a removed clause may stay on the method, and
///   those in a `#[cfg_attr(..)]` may be missing.
/// - The generated items are named after the type and the method. Two `impl` blocks
///   for `Stack<u8>` and `Stack<u16>` in one module cannot overload the same name.
#[proc_macro_attribute]
pub fn overloads(attribute: TokenStream, item: TokenStream) -> TokenStream {
    expand::overloads(attribute, item).unwrap_or_else(tokens::Error::into_compile_error)
}
