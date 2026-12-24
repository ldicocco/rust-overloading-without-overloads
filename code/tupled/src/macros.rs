// ANCHOR: overload
/// Define a named overload set.
///
/// ```
/// use tupled::{call, overload};
///
/// overload! {
///     /// The area of a shape.
///     pub fn area {
///         /// A square.
///         (side: f64) -> f64 { side * side }
///         /// A rectangle.
///         (w: f64, h: f64) -> f64 { w * h }
///         (name: &str) -> String { format!("the area of {name}") }
///     }
/// }
///
/// assert_eq!(call!(area(3.0)), 9.0);
/// assert_eq!(call!(area(2.0, 5.0)), 10.0);
/// assert_eq!(call!(area("a circle")), "the area of a circle");
/// ```
///
/// The macro defines two items with the name of the set: a type, which implements
/// [`Overload`](crate::Overload) once per clause, and a constant, the
/// [`Set`](crate::Set) that you call. `use shapes::area;` imports both. Doc
/// comments, `#[cfg(..)]` and lint levels such as `#[allow(..)]` are allowed on the
/// set and on each clause. To deprecate a set, add `#[allow(deprecated)]` to it as
/// well, because its own definition uses its name.
///
/// # Limitations
///
/// - Parameters are plain names, and clauses are not generic. Implement
///   [`Overload`](crate::Overload) by hand for a generic clause, or for one that
///   returns a borrow of its arguments.
/// - A clause cannot take or return an `impl Trait`.
/// - The name of the set cannot be reused for a local variable in its scope, as
///   with every constant.
/// - The set is closed: other crates cannot add clauses.
#[macro_export]
macro_rules! overload {
    (
        $(#[$meta:meta])*
        $vis:vis fn $name:ident {
            $(
                $(#[$clause_meta:meta])*
                ( $($arg:ident : $ty:ty),* $(,)? ) $(-> $ret:ty)? $body:block
            )+
        }
    ) => {
        $(#[$meta])*
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        $vis struct $name {}

        $(#[$meta])*
        #[allow(non_upper_case_globals)]
        $vis const $name: $crate::Set<$name> = $crate::Set::new($name {});

        // One item around the clauses, so that the attributes of the set reach them.
        $(#[$meta])*
        const _: () = {
            $(
                $(#[$clause_meta])*
                impl $crate::Overload<( $($ty,)* )> for $name {
                    type Output = $crate::__output!($($ret)?);

                    #[inline]
                    fn call(&self, ( $($arg,)* ): ( $($ty,)* )) -> Self::Output $body
                }
            )+
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __output {
    () => {
        ()
    };
    ($ret:ty) => {
        $ret
    };
}
// ANCHOR_END: overload

// ANCHOR: call
/// Call an overload set or an overloaded method with separate arguments.
///
/// | You write                    | It expands to               |
/// |------------------------------|-----------------------------|
/// | `call!(area(a, b))`          | `area.call((a, b,))`        |
/// | `call!((shapes::area)(a))`   | `(shapes::area).call((a,))` |
/// | `call!(self.shape.scale(k))` | `self.shape.scale((k,))`    |
/// | `call!(Shape::new(a))`       | `Shape::new((a,))`          |
///
/// The first two are for sets defined with [`overload!`](crate::overload!), and
/// the last two for methods defined with `#[overloads]`. A set that is not in
/// scope by its own name needs the parentheses of the second form, because a path
/// followed by arguments is an associated function. For a call in any other form, such
/// as `make_shape().scale(k)`, write the tuple yourself.
#[macro_export]
macro_rules! call {
    ($set:ident ( $($arg:expr),* $(,)? )) => {
        $set.call(( $($arg,)* ))
    };
    (( $set:expr ) ( $($arg:expr),* $(,)? )) => {
        ($set).call(( $($arg,)* ))
    };
    ($value:ident $(. $segment:tt)+ ( $($arg:expr),* $(,)? )) => {
        $value $(. $segment)+ (( $($arg,)* ))
    };
    ($head:ident $(:: $segment:ident)+ ( $($arg:expr),* $(,)? )) => {
        $head $(:: $segment)+ (( $($arg,)* ))
    };
}
// ANCHOR_END: call
