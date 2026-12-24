// ANCHOR: overload
/// The clauses of an overload set: what it does for the arguments `Args`.
///
/// `Args` is the tuple of the argument types. [`overload!`](crate::overload!)
/// writes one impl of this trait per clause. Write an impl by hand for a clause
/// that the macro cannot express, such as a generic one:
///
/// ```
/// use std::fmt::Display;
/// use tupled::{Overload, call, overload};
///
/// overload! {
///     fn show {
///         () -> String { "nothing".to_string() }
///     }
/// }
///
/// impl<A: Display, B: Display> Overload<(A, B)> for show {
///     type Output = String;
///     fn call(&self, (a, b): (A, B)) -> String {
///         format!("{a} and {b}")
///     }
/// }
///
/// assert_eq!(call!(show(1, "two")), "1 and two");
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no overload for the arguments `{Args}`",
    label = "no overload of `{Self}` takes these arguments"
)]
pub trait Overload<Args> {
    /// The result of this clause.
    type Output;

    /// Run the clause.
    fn call(&self, args: Args) -> Self::Output;
}
// ANCHOR_END: overload

// ANCHOR: set
/// An overload set as a value: what the name defined by
/// [`overload!`](crate::overload!) stands for.
///
/// `S` implements [`Overload`] once per clause. A `Set` can be stored and passed
/// to generic code like any other value:
///
/// ```
/// use tupled::{Overload, Set, overload};
///
/// overload! {
///     fn size {
///         (s: &str) -> usize { s.len() }
///         (n: u64) -> usize { n.to_string().len() }
///     }
/// }
///
/// fn total<S>(measure: Set<S>) -> usize
/// where
///     S: Overload<(&'static str,), Output = usize> + Overload<(u64,), Output = usize>,
/// {
///     measure.call(("abc",)) + measure.call((1234,))
/// }
///
/// assert_eq!(total(size), 7);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Set<S>(S);

impl<S> Set<S> {
    /// A set with the clauses of `clauses`.
    #[inline]
    pub const fn new(clauses: S) -> Self {
        Set(clauses)
    }

    /// Call the clause for `Args`. [`call!`](crate::call!) writes the tuple for
    /// you.
    #[inline]
    pub fn call<Args>(&self, args: Args) -> S::Output
    where
        S: Overload<Args>,
    {
        self.0.call(args)
    }
}
// ANCHOR_END: set
