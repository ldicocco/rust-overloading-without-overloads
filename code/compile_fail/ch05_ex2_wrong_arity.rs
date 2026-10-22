// harness: compile-fail E0593
//! Exercise 2: `signature_of_2` called with a one-argument function.
use std::any::type_name;

fn signature_of_2<F, A, B, R>(_: &F) -> String
where
    F: Fn(A, B) -> R,
{
    format!(
        "fn({}, {}) -> {}",
        type_name::<A>(),
        type_name::<B>(),
        type_name::<R>()
    )
}

fn parse_port(s: &str) -> u16 {
    s.parse().unwrap_or(80)
}

// ANCHOR: caller
pub fn caller() -> String {
    signature_of_2(&parse_port)
}
// ANCHOR_END: caller
