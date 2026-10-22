// harness: compile-fail "MIN must not be greater than MAX" extern=overload_lab
//! A procedural macro reports bad input with `compile_error!`, at the tokens
//! that are wrong.

use overload_lab::all_tuples;

pub trait Arity {
    const ARITY: usize;
}

macro_rules! impl_arity {
    ($($T:ident),*) => {
        impl<$($T),*> Arity for ($($T,)*) {
            const ARITY: usize = <[&str]>::len(&[$(stringify!($T)),*]);
        }
    };
}

// ANCHOR: call
all_tuples!(impl_arity, 4, 2, T);
// ANCHOR_END: call
