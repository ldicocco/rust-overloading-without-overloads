// harness: compile-fail "use of `async fn` in public traits is discouraged"
//! The compiler warns about `async fn` in a public trait; here the warning is
//! turned into an error so that it can be shown.
#![deny(async_fn_in_trait)]

pub trait Extract: Sized {
    async fn extract(input: &str) -> Option<Self>;
}
