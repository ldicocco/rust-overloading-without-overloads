// harness: compile-fail E0403
//! Exercise 1: the recursive macro does not check its names; a repeated name
//! becomes a repeated generic parameter.

pub trait Describe {
    fn describe(&self) -> usize;
}

macro_rules! impl_describe {
    ($($T:ident),*) => {
        impl<$($T),*> Describe for ($($T,)*) {
            fn describe(&self) -> usize {
                0
            }
        }
    };
}

macro_rules! impl_every_prefix {
    ([$($done:ident)*]) => {
        impl_describe!($($done),*);
    };
    ([$($done:ident)*] $next:ident $($rest:ident)*) => {
        impl_describe!($($done),*);
        impl_every_prefix!([$($done)* $next] $($rest)*);
    };
}

// ANCHOR: solution
impl_every_prefix!([] A B A);
// ANCHOR_END: solution
