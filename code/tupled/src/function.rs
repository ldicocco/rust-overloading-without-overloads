use crate::{Context, FromContext, private};

// ANCHOR: function
/// A function or closure that takes its arguments as one tuple.
///
/// Every `F: Fn(A1, .., An) -> R` with up to sixteen arguments implements
/// `Function<(A1, .., An)>`. For a function item or a closure with annotated
/// parameters, the compiler infers `Args`.
///
/// ```
/// use tupled::Function;
///
/// fn apply<F: Function<Args>, Args>(f: F, args: Args) -> F::Output {
///     f.call_with(args)
/// }
///
/// assert_eq!(apply(|a: i32, b: i32| a + b, (2, 3)), 5);
/// assert_eq!(apply(str::len, ("four",)), 4);
/// ```
///
/// Functions with the same arguments and the same result have a common type,
/// `dyn Function`:
///
/// ```
/// use tupled::Function;
///
/// let steps: [&dyn Function<(u8,), Output = u8>; 2] = [&|n| n + 1, &u8::reverse_bits];
/// assert_eq!(steps.iter().fold(0, |n, step| step.call_with((n,))), 128);
/// ```
///
/// Such an object is called with `call_with`, and is not a function itself. Where one is
/// expected, wrap it in a closure: `|n: u8| steps[0].call_with((n,))`.
///
/// This trait is sealed: other crates can use it and cannot implement it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a function that `tupled` can call",
    label = "expected a function or closure of at most 16 arguments",
    note = "group arguments into tuples to pass more than 16: a tuple of extractors is \
            an extractor"
)]
pub trait Function<Args> {
    /// The result of the function.
    type Output;

    /// Call the function with the elements of `args` as its arguments.
    fn call_with(&self, args: Args) -> Self::Output;

    #[doc(hidden)]
    fn __seal(&self) -> private::Seal;
}
// ANCHOR_END: function

// ANCHOR: arity
/// Both halves of the pattern for one arity: spread a tuple over the parameters
/// of a function, and extract a tuple from a context.
macro_rules! arity {
    ($($A:ident)*) => {
        #[allow(non_snake_case)]
        impl<Func, Ret, $($A),*> Function<($($A,)*)> for Func
        where
            Func: Fn($($A),*) -> Ret,
        {
            type Output = Ret;

            #[inline]
            fn call_with(&self, ($($A,)*): ($($A,)*)) -> Ret {
                self($($A),*)
            }

            fn __seal(&self) -> private::Seal {
                private::Seal
            }
        }

        /// Extracts the elements from left to right, up to the first failure.
        #[allow(unused_variables)]
        impl<Ctx: Context, $($A: FromContext<Ctx>),*> FromContext<Ctx> for ($($A,)*) {
            #[inline]
            fn from_context(ctx: &mut Ctx) -> Result<Self, Ctx::Output> {
                Ok(($($A::from_context(ctx)?,)*))
            }
        }
    };
}

/// `arity!` for every prefix of a list of names.
macro_rules! arities {
    ([$($done:ident)*]) => { arity!($($done)*); };
    ([$($done:ident)*] $next:ident $($rest:ident)*) => {
        arity!($($done)*);
        arities!([$($done)* $next] $($rest)*);
    };
}

arities!([] A1 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11 A12 A13 A14 A15 A16);
// ANCHOR_END: arity
