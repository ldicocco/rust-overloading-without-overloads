// harness: compile-fail E0207
//! A number says how many arguments there are, but not what they are: with a
//! generic argument type, the impl has a parameter its head does not mention.
pub trait FromArg: Sized {
    fn from_arg(arg: &str) -> Option<Self>;
}

pub trait ByArity<const N: usize> {
    fn call(self, args: &[&str]) -> Option<String>;
}

// ANCHOR: impl
impl<F, A> ByArity<1> for F
where
    F: Fn(A) -> String,
    A: FromArg,
{
    fn call(self, args: &[&str]) -> Option<String> {
        Some(self(A::from_arg(args.first()?)?))
    }
}
// ANCHOR_END: impl
