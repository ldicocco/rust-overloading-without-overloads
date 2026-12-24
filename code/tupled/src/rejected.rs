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
