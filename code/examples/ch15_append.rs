// harness: run
//! Appending two heterogeneous lists, and joining two tuples through them, the
//! way warp combines what two filters extract.
//!
//! Run with: `cargo run --example ch15_append`

use overload_lab::all_tuples;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HNil;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HCons<H, T>(pub H, pub T);

macro_rules! hlist {
    () => { HNil };
    ($head:expr $(, $rest:expr)* $(,)?) => { HCons($head, hlist!($($rest),*)) };
}

macro_rules! HList {
    () => { HNil };
    ($head:ty $(, $rest:ty)* $(,)?) => { HCons<$head, HList!($($rest),*)> };
}

/// `hlist_pat![a, b]` is the pattern `HCons(a, HCons(b, HNil))`.
macro_rules! hlist_pat {
    () => { HNil };
    ($head:pat $(, $rest:pat)* $(,)?) => { HCons($head, hlist_pat!($($rest),*)) };
}

// ANCHOR: append
/// Put `Rhs` at the end of `Self`.
pub trait Append<Rhs> {
    type Output;
    fn append(self, rhs: Rhs) -> Self::Output;
}

/// The empty list followed by `Rhs` is `Rhs`.
impl<Rhs> Append<Rhs> for HNil {
    type Output = Rhs;
    fn append(self, rhs: Rhs) -> Rhs {
        rhs
    }
}

/// `HCons(h, t)` followed by `Rhs` is `HCons(h, t followed by Rhs)`.
impl<H, T: Append<Rhs>, Rhs> Append<Rhs> for HCons<H, T> {
    type Output = HCons<H, T::Output>;
    fn append(self, rhs: Rhs) -> Self::Output {
        HCons(self.0, self.1.append(rhs))
    }
}
// ANCHOR_END: append

// ANCHOR: conversions
/// Tuples to lists.
pub trait IntoHList {
    type HList;
    fn into_hlist(self) -> Self::HList;
}

/// Lists to tuples.
pub trait IntoTuple {
    type Tuple;
    fn into_tuple(self) -> Self::Tuple;
}

/// One pair of conversions per arity: tuples are where the cap comes back.
macro_rules! tuple_conversions {
    ($($T:ident),*) => {
        #[allow(non_snake_case, clippy::unused_unit)]
        impl<$($T),*> IntoHList for ($($T,)*) {
            type HList = HList![$($T),*];
            fn into_hlist(self) -> Self::HList {
                let ($($T,)*) = self;
                hlist![$($T),*]
            }
        }

        #[allow(non_snake_case, clippy::unused_unit)]
        impl<$($T),*> IntoTuple for HList![$($T),*] {
            type Tuple = ($($T,)*);
            fn into_tuple(self) -> Self::Tuple {
                let hlist_pat![$($T),*] = self;
                ($($T,)*)
            }
        }
    };
}
all_tuples!(tuple_conversions, 0, 6, T);
// ANCHOR_END: conversions

// ANCHOR: combine
/// Join two tuples: tuple → list, append, list → tuple.
pub fn combine<A, B>(
    a: A,
    b: B,
) -> <<A::HList as Append<B::HList>>::Output as IntoTuple>::Tuple
where
    A: IntoHList,
    B: IntoHList,
    A::HList: Append<B::HList>,
    <A::HList as Append<B::HList>>::Output: IntoTuple,
{
    a.into_hlist().append(b.into_hlist()).into_tuple()
}
// ANCHOR_END: combine

fn short<T>(_: &T) -> String {
    std::any::type_name::<T>().replace("ch15_append::", "")
}

fn main() {
    // ANCHOR: main
    let left = hlist![1, "two"];
    let right = hlist![3.0, 'x'];
    let both = left.append(right);
    println!("{both:?}");
    println!("{}", short(&both));

    let empty_first = HNil.append(hlist![true]);
    println!("{empty_first:?}");

    let joined = combine((1, "two"), (3.0, 'x'));
    println!("{joined:?}");
    let with_unit = combine((), ("only",));
    println!("{with_unit:?}");
    // ANCHOR_END: main
}
