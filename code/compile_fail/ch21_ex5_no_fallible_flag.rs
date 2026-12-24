// harness: compile-fail E0119
//! Without rhai's flag `F`, the impl for functions that return `R` and the one
//! for functions that return `Result<R, String>` overlap.

// ANCHOR: overlap
pub trait NativeFunc<A, R> {
    fn call(&self, a: A) -> Result<String, String>;
}

impl<Func, A, R> NativeFunc<(A,), R> for Func
where
    Func: Fn(A) -> R,
    R: ToString,
{
    fn call(&self, (a,): (A,)) -> Result<String, String> {
        Ok(self(a).to_string())
    }
}

impl<Func, A, R> NativeFunc<(A,), R> for Func
where
    Func: Fn(A) -> Result<R, String>,
    R: ToString,
{
    fn call(&self, (a,): (A,)) -> Result<String, String> {
        self(a).map(|r| r.to_string())
    }
}
// ANCHOR_END: overlap
