// harness: compile-fail E0277 extern=overload_lab
//! Lists can be appended at any length, but the conversion back to a tuple
//! exists only for the arities a macro generated (here 0 to 6).
use overload_lab::all_tuples;

pub struct HNil;
pub struct HCons<H, T>(H, T);

pub trait Append<Rhs> {
    type Output;
}
impl<Rhs> Append<Rhs> for HNil {
    type Output = Rhs;
}
impl<H, T: Append<Rhs>, Rhs> Append<Rhs> for HCons<H, T> {
    type Output = HCons<H, T::Output>;
}

pub trait IntoHList {
    type HList;
}
pub trait IntoTuple {
    type Tuple;
}
macro_rules! list {
    () => { HNil };
    ($head:ident $(, $rest:ident)*) => { HCons<$head, list!($($rest),*)> };
}
macro_rules! conversions {
    ($($T:ident),*) => {
        impl<$($T),*> IntoHList for ($($T,)*) { type HList = list!($($T),*); }
        impl<$($T),*> IntoTuple for list!($($T),*) { type Tuple = ($($T,)*); }
    };
}
all_tuples!(conversions, 0, 6, T);

// ANCHOR: caller
type Combined<A, B> =
    <<<A as IntoHList>::HList as Append<<B as IntoHList>::HList>>::Output as IntoTuple>::Tuple;

pub fn caller(_seven: Combined<(u8, u8, u8, u8), (u8, u8, u8)>) {}
// ANCHOR_END: caller
