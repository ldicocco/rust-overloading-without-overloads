// harness: compile-fail E0277 extern=mini_axum
//! Exercise 18.1: the assertion helpers find the bad argument, and because
//! `Query<T>` has a single impl, the compiler explains why.

use mini_axum::{FromRequest, FromRequestParts, Method, Query};

/// Paging parameters. The author forgot to implement `FromPairs` for it.
pub struct Paging {
    pub page: u32,
}

fn assert_parts<T: FromRequestParts<S>, S>() {}
fn assert_last<T: FromRequest<S, M>, S, M>() {}

// ANCHOR: checks
pub fn check_list_notes() {
    assert_parts::<Query<Paging>, ()>();
    assert_last::<Method, (), _>();
}
// ANCHOR_END: checks
