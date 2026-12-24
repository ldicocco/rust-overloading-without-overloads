// harness: compile-fail E0119
//! What a new blanket impl does to the users of a library.

// ANCHOR: next_version
/// Stands for the next version of `tupled`, with one impl more.
pub mod tupled {
    pub trait Context {
        type Output;
    }
    pub trait FromContext<C: Context>: Sized {
        fn from_context(ctx: &mut C) -> Result<Self, C::Output>;
    }

    // New: an extractor may be absent.
    impl<C: Context, T: FromContext<C>> FromContext<C> for Option<T> {
        fn from_context(ctx: &mut C) -> Result<Self, C::Output> {
            Ok(T::from_context(ctx).ok())
        }
    }
}
// ANCHOR_END: next_version

// ANCHOR: user
/// Stands for a program that compiled with the version before.
pub mod program {
    use super::tupled::{Context, FromContext};

    pub struct Line(Option<u32>);
    impl Context for Line {
        type Output = String;
    }

    impl FromContext<Line> for u32 {
        fn from_context(line: &mut Line) -> Result<Self, String> {
            line.0.take().ok_or("no number".to_string())
        }
    }
    impl FromContext<Line> for Option<u32> {
        fn from_context(line: &mut Line) -> Result<Self, String> {
            Ok(line.0.take())
        }
    }
}
// ANCHOR_END: user
