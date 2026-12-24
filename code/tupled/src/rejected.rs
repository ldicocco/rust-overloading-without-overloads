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
