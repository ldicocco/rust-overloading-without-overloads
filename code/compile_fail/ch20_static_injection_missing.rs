// harness: compile-fail E0277 workspace=ecosystem extern=frunk
//! A handler asks for a dependency that the list does not have.
use frunk::hlist::{HList, Sculptor};
use frunk::{Generic, hlist};

pub struct Config;
pub struct Pool;
pub struct Clock;

// ANCHOR: inject
/// `inject` of `ch20_static_injection`, for functions of two arguments.
pub fn inject<F, A, B, Out, Deps, Indices>(f: F, deps: Deps) -> Out
where
    F: Fn(A, B) -> Out,
    Deps: Sculptor<<(A, B) as Generic>::Repr, Indices>,
{
    let (wanted, _) = deps.sculpt();
    let (a, b) = frunk::from_generic(wanted);
    f(a, b)
}

fn report(_: Config, _: Clock) -> String {
    "report".to_string()
}

pub fn caller() -> String {
    inject(report, hlist![Config, Pool])
}
// ANCHOR_END: inject
