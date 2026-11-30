//! Reusable constructions for ad hoc polymorphism ("overloading") in Rust.
//!
//! - [`Overload`], [`overload!`] and [`ov!`]: named overload sets of free
//!   functions, resolved at compile time from the tuple of argument types.
//! - [`overloads`] (attribute, from `overload-macros`): the same for methods of
//!   an inherent `impl` block.
//! - [`extractor_framework!`]: the Axum/Bevy handler mechanism, generated once
//!   for any context type.
//! - [`all_tuples!`] and [`all_tuples_split!`] (from `overload-macros`): invoke a
//!   macro once per arity.

pub use overload_macros::{all_tuples, all_tuples_split, overloads};

// ---------------------------------------------------------------------------------
// Named overload sets
// ---------------------------------------------------------------------------------

// ANCHOR: overload_trait
/// An overload set: a value that can be called with several argument tuples.
///
/// `Args` is the tuple of the argument types, as in the `Fn` traits: a set that
/// accepts `(f64, f64)` implements `Overload<(f64, f64)>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no overload for the arguments `{Args}`",
    label = "no overload of `{Self}` takes these arguments"
)]
pub trait Overload<Args> {
    type Output;
    fn call(&self, args: Args) -> Self::Output;
}
// ANCHOR_END: overload_trait

// ANCHOR: overload_macro
/// Define an overload set: a unit struct with one `Overload` impl per clause.
///
/// ```
/// use overload_lab::{ov, overload};
///
/// overload! {
///     pub fn size {
///         (s: &str) -> usize { s.len() }
///         (v: Vec<u8>) -> usize { v.len() }
///         (w: u32, h: u32) -> u32 { w * h }
///     }
/// }
///
/// assert_eq!(ov!(size("abc")), 3);
/// assert_eq!(ov!(size(vec![1, 2])), 2);
/// assert_eq!(ov!(size(3, 4)), 12);
/// ```
#[macro_export]
macro_rules! overload {
    (
        $(#[$meta:meta])*
        $vis:vis fn $name:ident {
            $( ( $($arg:ident : $ty:ty),* $(,)? ) -> $ret:ty $body:block )+
        }
    ) => {
        $(#[$meta])*
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, Default)]
        $vis struct $name;
        $(
            impl $crate::Overload<( $($ty,)* )> for $name {
                type Output = $ret;
                fn call(&self, ( $($arg,)* ): ( $($ty,)* )) -> $ret $body
            }
        )+
    };
}
// ANCHOR_END: overload_macro

// ANCHOR: ov_macro
/// Call an overload set, or an overloaded method, with ordinary-looking syntax.
///
/// | You write              | It expands to                       |
/// |------------------------|-------------------------------------|
/// | `ov!(area(a, b))`      | `Overload::call(&area, (a, b,))`    |
/// | `ov!(shape.scale(k))`  | `shape.scale((k,))`                 |
/// | `ov!(Shape::new(a))`   | `Shape::new((a,))`                  |
/// | `ov!(expr; a, b)`      | `Overload::call(&expr, (a, b,))`    |
#[macro_export]
macro_rules! ov {
    ($recv:ident . $method:ident ( $($a:expr),* $(,)? )) => {
        $recv.$method(( $($a,)* ))
    };
    ($set:ident ( $($a:expr),* $(,)? )) => {
        $crate::Overload::call(&$set, ( $($a,)* ))
    };
    ($head:ident $(:: $tail:ident)+ ( $($a:expr),* $(,)? )) => {
        $head $(:: $tail)+ (( $($a,)* ))
    };
    ($set:expr ; $($a:expr),* $(,)?) => {
        $crate::Overload::call(&$set, ( $($a,)* ))
    };
}
// ANCHOR_END: ov_macro

// ---------------------------------------------------------------------------------
// A framework generator
// ---------------------------------------------------------------------------------

// ANCHOR: framework_macro
/// Generate an extractor trait and a handler trait for a context type, with
/// blanket impls of the handler trait for every function or closure of up to
/// twelve arguments whose arguments are all extractors and whose result
/// converts into the output type.
///
/// ```
/// use overload_lab::extractor_framework;
///
/// pub struct Ctx {
///     words: Vec<String>,
/// }
///
/// extractor_framework! {
///     context   = Ctx;
///     output    = String;
///     extractor = FromCtx;
///     handler   = CtxHandler;
/// }
///
/// struct First(String);
/// impl FromCtx for First {
///     fn extract(ctx: &mut Ctx) -> Result<Self, String> {
///         ctx.words.first().cloned().map(First).ok_or_else(|| "no words".into())
///     }
/// }
///
/// fn run<T, H: CtxHandler<T>>(h: H, words: &[&str]) -> String {
///     let mut ctx = Ctx { words: words.iter().map(|w| w.to_string()).collect() };
///     h.call(&mut ctx)
/// }
///
/// assert_eq!(run(|First(w): First| w.to_uppercase(), &["hi"]), "HI");
/// assert_eq!(run(|First(w): First| w, &[]), "no words");
/// assert_eq!(run(|| "constant", &[]), "constant");
/// ```
#[macro_export]
macro_rules! extractor_framework {
    (
        context   = $Ctx:ty;
        output    = $Out:ty;
        extractor = $Extract:ident;
        handler   = $Handler:ident;
    ) => {
        /// A value that can be built from (a mutable view of) the context.
        ///
        /// An `Err` is the output of the whole call: the handler does not run.
        pub trait $Extract: Sized {
            fn extract(ctx: &mut $Ctx) -> ::core::result::Result<Self, $Out>;
        }

        /// A function whose arguments are all extractors. `T` is a tag, inferred
        /// from the signature: the tuple of the argument types.
        #[diagnostic::on_unimplemented(
            message = "`{Self}` is not a handler for this framework",
            note = "every argument must implement the framework's extractor trait, \
                    the result must convert into its output type, and there can be \
                    at most twelve arguments"
        )]
        pub trait $Handler<T>: Clone + 'static {
            fn call(self, ctx: &mut $Ctx) -> $Out;

            /// Erase the handler's type (and its tag) into a boxed closure.
            fn into_boxed(self) -> ::std::boxed::Box<dyn Fn(&mut $Ctx) -> $Out> {
                ::std::boxed::Box::new(move |ctx| self.clone().call(ctx))
            }
        }

        $crate::__extractor_arities!(
            $Ctx, $Out, $Extract, $Handler;
            [] A1 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11 A12
        );
    };
}

/// Emit the impl for every prefix of the list of type names: `[]`, `[A1]`,
/// `[A1 A2]`, ... (a recursive macro: each step moves one name into the prefix).
#[doc(hidden)]
#[macro_export]
macro_rules! __extractor_arities {
    ($Ctx:ty, $Out:ty, $Extract:ident, $Handler:ident; [$($done:ident)*]) => {
        $crate::__extractor_arity!($Ctx, $Out, $Extract, $Handler; $($done),*);
    };
    (
        $Ctx:ty, $Out:ty, $Extract:ident, $Handler:ident;
        [$($done:ident)*] $next:ident $($rest:ident)*
    ) => {
        $crate::__extractor_arity!($Ctx, $Out, $Extract, $Handler; $($done),*);
        $crate::__extractor_arities!(
            $Ctx, $Out, $Extract, $Handler; [$($done)* $next] $($rest)*
        );
    };
}

/// The impl for one arity.
#[doc(hidden)]
#[macro_export]
macro_rules! __extractor_arity {
    ($Ctx:ty, $Out:ty, $Extract:ident, $Handler:ident; $($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<Func, Ret, $($A),*> $Handler<( $($A,)* )> for Func
        where
            Func: FnOnce($($A),*) -> Ret + Clone + 'static,
            Ret: ::core::convert::Into<$Out>,
            $( $A: $Extract, )*
        {
            fn call(self, ctx: &mut $Ctx) -> $Out {
                $(
                    let $A = match <$A as $Extract>::extract(ctx) {
                        ::core::result::Result::Ok(value) => value,
                        ::core::result::Result::Err(out) => return out,
                    };
                )*
                self($($A),*).into()
            }
        }
    };
}
// ANCHOR_END: framework_macro

#[cfg(test)]
mod tests {
    use crate::Overload;

    overload! {
        fn describe {
            (n: i32) -> String { format!("int {n}") }
            (s: &str) -> String { format!("str {s}") }
            () -> &'static str { "nothing" }
            (a: i32, b: &str) -> (i32, usize) { (a, b.len()) }
        }
    }

    #[test]
    fn overload_sets_resolve_by_argument_tuple() {
        assert_eq!(ov!(describe(7)), "int 7");
        assert_eq!(ov!(describe("x")), "str x");
        assert_eq!(ov!(describe()), "nothing");
        assert_eq!(ov!(describe(1, "abc")), (1, 3));
        assert_eq!(describe.call((2,)), "int 2");
    }

    struct Counter {
        n: i64,
    }

    #[crate::overloads]
    impl Counter {
        fn new() -> Self {
            Counter { n: 0 }
        }
        fn new(n: i64) -> Self {
            Counter { n }
        }
        fn add(&mut self, k: i64) {
            self.n += k;
        }
        fn add(&mut self, a: i64, b: i64) {
            self.n += a * b;
        }
        fn add<T: AsRef<str>>(&mut self, s: T, _marker: ()) {
            self.n += i64::try_from(s.as_ref().len()).expect("a short string");
        }
        fn get(&self) -> i64 {
            self.n
        }
    }

    #[test]
    fn overloaded_methods() {
        let mut c = ov!(Counter::new(10));
        ov!(c.add(1));
        ov!(c.add(2, 3));
        c.add(("four", ()));
        assert_eq!(c.get(), 21);
        assert_eq!(Counter::new(()).get(), 0);
    }

    pub struct Words {
        words: Vec<&'static str>,
        next: usize,
    }

    extractor_framework! {
        context   = Words;
        output    = String;
        extractor = FromWords;
        handler   = WordsHandler;
    }

    struct Next(&'static str);
    impl FromWords for Next {
        fn extract(ctx: &mut Words) -> Result<Self, String> {
            let w = ctx.words.get(ctx.next).ok_or("out of words")?;
            ctx.next += 1;
            Ok(Next(w))
        }
    }

    fn run<T, H: WordsHandler<T>>(h: H, words: &[&'static str]) -> String {
        h.call(&mut Words {
            words: words.to_vec(),
            next: 0,
        })
    }

    #[test]
    fn framework_handles_arities_zero_to_twelve() {
        assert_eq!(run(|| "zero", &[]), "zero");
        assert_eq!(
            run(
                |Next(a): Next, Next(b): Next| format!("{b}{a}"),
                &["x", "y"]
            ),
            "yx"
        );
        let twelve = |Next(a): Next,
                      _: Next,
                      _: Next,
                      _: Next,
                      _: Next,
                      _: Next,
                      _: Next,
                      _: Next,
                      _: Next,
                      _: Next,
                      _: Next,
                      Next(l): Next| format!("{a}..{l}");
        let words = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
        assert_eq!(run(twelve, &words), "a..l");
        assert_eq!(run(twelve, &words[..3]), "out of words");
        let boxed = (|Next(a): Next| a.to_string()).into_boxed();
        assert_eq!(
            boxed(&mut Words {
                words: vec!["boxed"],
                next: 0
            }),
            "boxed"
        );
    }
}
