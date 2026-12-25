//! Programs that must not compile, as documentation tests that rustdoc runs and
//! nobody reads. Each repeats a program of the tests with one mistake in it.

// ANCHOR: arguments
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
// ANCHOR_END: arguments

/// `Function` is sealed.
///
/// ```compile_fail,E0046
/// struct Mine;
/// impl tupled::Function<()> for Mine {
///     type Output = ();
///     fn call_with(&self, _: ()) {}
/// }
/// ```
///
/// Also for a type without a size, which could leave out a method that asks for
/// `Self: Sized`:
///
/// ```compile_fail,E0046
/// struct Mine([u8]);
/// impl tupled::Function<()> for Mine {
///     type Output = ();
///     fn call_with(&self, _: ()) {}
/// }
/// ```
pub struct Sealed;

/// No clause for these arguments. The set needs two clauses: with only one, the
/// compiler expects that one's types and reports a mismatch, E0308.
///
/// ```compile_fail,E0277
/// tupled::overload! {
///     fn area {
///         (side: f64) -> f64 { side * side }
///         (w: f64, h: f64) -> f64 { w * h }
///     }
/// }
/// tupled::call!(area("a circle"));
/// ```
pub struct NoClause;

/// A private clause of a public method. The method would make it public.
///
/// ```compile_fail
/// struct Door;
/// #[tupled::overloads]
/// impl Door {
///     pub fn open(&self) {}
///     fn open(&self, _master_key: u32) {}
/// }
/// ```
///
/// The same program with two public clauses compiles:
///
/// ```
/// struct Door;
/// #[tupled::overloads]
/// impl Door {
///     pub fn open(&self) {}
///     pub fn open(&self, _master_key: u32) {}
/// }
/// ```
#[cfg(feature = "macros")]
pub struct MixedVisibility;

/// The trait behind a private method is private too, and opens no way to it.
///
/// ```compile_fail,E0603
/// mod house {
///     pub struct Door;
///     #[tupled::overloads]
///     impl Door {
///         fn open(&self) {}
///         fn open(&self, _master_key: u32) {}
///     }
/// }
/// use house::__overload_Door_open;
/// house::Door.__call(());
/// ```
///
/// The same program with public clauses compiles:
///
/// ```
/// mod house {
///     pub struct Door;
///     #[tupled::overloads]
///     impl Door {
///         pub fn open(&self) {}
///         pub fn open(&self, _master_key: u32) {}
///     }
/// }
/// use house::__overload_Door_open;
/// house::Door.__call(());
/// ```
#[cfg(feature = "macros")]
pub struct HiddenTrait;

/// A result that must be used, from a clause with a condition that holds.
///
/// ```compile_fail
/// #![deny(unused_must_use)]
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     #[cfg_attr(true, must_use = "it left the queue")]
///     fn pop(&self) -> u8 { 1 }
///     fn pop(&self, _count: u8) -> u8 { 2 }
/// }
/// Queue.pop((1,));
/// ```
///
/// With a condition that does not hold, or on a clause that is not there, the
/// attribute is not there either:
///
/// ```
/// #![deny(unused_must_use)]
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     #[cfg_attr(false, must_use)]
///     fn pop(&self) -> u8 { 1 }
///     #[cfg(false)]
///     #[must_use]
///     fn pop(&self, _all: Missing) -> u8 { 3 }
///     fn pop(&self, _count: u8) -> u8 { 2 }
/// }
/// Queue.pop((1,));
/// ```
#[cfg(feature = "macros")]
pub struct ConditionalMustUse;

/// An attribute without an effect is reported, as on any other method. A clause cannot
/// be deprecated on its own:
///
/// ```compile_fail
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     #[deprecated]
///     fn pop(&self) {}
///     fn pop(&self, _count: u8) {}
/// }
/// ```
///
/// Nor is an attribute lost whose condition was forgotten:
///
/// ```compile_fail,E0539
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     #[cfg_attr(inline(always))]
///     fn pop(&self) {}
///     fn pop(&self, _count: u8) {}
/// }
/// ```
///
/// The same goes for one whose condition is invalid:
///
/// ```compile_fail,E0539
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     #[cfg_attr(feature("std"), must_use)]
///     fn pop(&self) -> u8 { 1 }
///     #[must_use]
///     fn pop(&self, _count: u8) -> u8 { 2 }
/// }
/// ```
///
/// And no condition is lost with its attribute. The method has one `#[must_use]`, that of
/// the second clause, but the misspelled condition of the first is reported:
///
/// ```compile_fail
/// #![deny(unexpected_cfgs)]
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     #[cfg_attr(unix_like, must_use)]
///     fn pop(&self) -> u8 { 1 }
///     #[must_use]
///     fn pop(&self, _count: u8) -> u8 { 2 }
/// }
/// ```
///
/// So is one on a clause that is not there, if it comes before the `#[cfg(..)]`:
///
/// ```compile_fail
/// #![deny(unexpected_cfgs)]
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     #[cfg_attr(unix_like, inline)]
///     #[cfg(false)]
///     fn pop(&self) -> u8 { 1 }
///     fn pop(&self, _count: u8) -> u8 { 2 }
/// }
/// ```
///
/// With a condition that exists, the first of the two programs compiles:
///
/// ```
/// #![deny(unexpected_cfgs)]
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     #[cfg_attr(unix, must_use)]
///     fn pop(&self) -> u8 { 1 }
///     #[must_use]
///     fn pop(&self, _count: u8) -> u8 { 2 }
/// }
/// ```
///
/// Without any of these attributes, the program compiles too:
///
/// ```
/// struct Queue;
/// #[tupled::overloads]
/// impl Queue {
///     fn pop(&self) {}
///     fn pop(&self, _count: u8) {}
/// }
/// ```
#[cfg(feature = "macros")]
pub struct UselessAttribute;
