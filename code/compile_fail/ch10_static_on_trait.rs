// harness: compile-fail "incompatible lifetime on type"
//! If the query-data trait itself required `'static`, a signature could not say
//! `Query<&Position>`: the elided lifetime of `&Position` is a parameter of the
//! function, and nothing makes it `'static`.
use std::marker::PhantomData;

pub struct Position(pub f32);

// ANCHOR: trait
pub trait QueryData: 'static {}
impl<T: 'static> QueryData for &'static T {}

pub struct Query<D: QueryData>(PhantomData<D>);
// ANCHOR_END: trait

// ANCHOR: system
pub fn movement(_query: Query<&Position>) {}
// ANCHOR_END: system
