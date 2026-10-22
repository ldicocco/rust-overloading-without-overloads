// harness: run
//! Axum's shape: every tuple as an initial segment and a last element, and a
//! macro that takes the name of another macro.
//!
//! Run with: `cargo run --example ch13_split_last`

// ANCHOR: trait
/// Split a tuple into all its elements but the last, and the last.
trait SplitLast {
    type Init;
    type Last;
    fn split_last(self) -> (Self::Init, Self::Last);
}
// ANCHOR_END: trait

// ANCHOR: impl_macro
macro_rules! impl_split_last {
    ([$($I:ident),*], $L:ident) => {
        #[allow(non_snake_case)]
        impl<$($I,)* $L> SplitLast for ($($I,)* $L,) {
            type Init = ($($I,)*);
            type Last = $L;
            fn split_last(self) -> (Self::Init, Self::Last) {
                let ($($I,)* $L,) = self;
                (($($I,)*), $L)
            }
        }
    };
}
// ANCHOR_END: impl_macro

// ANCHOR: all_the_tuples
/// Like axum's `all_the_tuples!`: a fixed list of invocations of whatever
/// macro it is given. Here it stops at four.
macro_rules! all_the_tuples {
    ($name:ident) => {
        $name!([], T1);
        $name!([T1], T2);
        $name!([T1, T2], T3);
        $name!([T1, T2, T3], T4);
    };
}

all_the_tuples!(impl_split_last);
// ANCHOR_END: all_the_tuples

fn main() {
    let (init, last) = (1u8, "two", 3.0, 'x').split_last();
    println!("init = {init:?}, last = {last:?}");
    let (init, last) = ("solo",).split_last();
    println!("init = {init:?}, last = {last:?}");
}
