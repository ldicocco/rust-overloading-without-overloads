// harness: run
//! A heterogeneous list: a list whose elements have different types, built from
//! nested pairs, so that one recursive impl can work on lists of any length.
//!
//! Run with: `cargo run --example ch15_hlist`

// ANCHOR: types
/// The empty list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HNil;

/// A head element of type `H` in front of a tail list of type `T`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HCons<H, T>(pub H, pub T);
// ANCHOR_END: types

// ANCHOR: macros
/// `hlist![a, b, c]` is `HCons(a, HCons(b, HCons(c, HNil)))`.
macro_rules! hlist {
    () => { HNil };
    ($head:expr $(, $rest:expr)* $(,)?) => { HCons($head, hlist!($($rest),*)) };
}

/// `HList![A, B, C]` is the type `HCons<A, HCons<B, HCons<C, HNil>>>`.
macro_rules! HList {
    () => { HNil };
    ($head:ty $(, $rest:ty)* $(,)?) => { HCons<$head, HList!($($rest),*)> };
}
// ANCHOR_END: macros

// ANCHOR: len
/// The length of a list, computed from its type alone.
pub trait Len {
    const LEN: usize;
}

impl Len for HNil {
    const LEN: usize = 0;
}

impl<H, T: Len> Len for HCons<H, T> {
    const LEN: usize = 1 + T::LEN;
}
// ANCHOR_END: len

// ANCHOR: describe
/// Describe every element, whatever its type, as long as it is `Debug`.
pub trait DescribeAll {
    fn describe_all(&self, out: &mut Vec<String>);
}

impl DescribeAll for HNil {
    fn describe_all(&self, _: &mut Vec<String>) {}
}

impl<H: std::fmt::Debug, T: DescribeAll> DescribeAll for HCons<H, T> {
    fn describe_all(&self, out: &mut Vec<String>) {
        out.push(format!("{:?}: {}", self.0, std::any::type_name::<H>()));
        self.1.describe_all(out);
    }
}
// ANCHOR_END: describe

fn main() {
    // ANCHOR: main
    let list: HList![i32, &str, f64] = hlist![1, "two", 3.0];
    println!("{list:?}");
    println!("length: {}", <HList![i32, &str, f64] as Len>::LEN);

    // The head and the tail are just the two fields of the outer pair.
    let HCons(head, tail) = list;
    println!("head: {head}, tail: {tail:?}");

    let mut lines = Vec::new();
    list.describe_all(&mut lines);
    for line in lines {
        println!("  {line}");
    }
    // ANCHOR_END: main
}
