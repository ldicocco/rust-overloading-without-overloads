//! Call syntax for overload sets: `Set<S>` implements the `Fn` traits for every
//! argument tuple that `S` has a clause for.

// ANCHOR: impls
use core::marker::Tuple;

use crate::{Overload, Set};

impl<Args: Tuple, S: Overload<Args>> FnOnce<Args> for Set<S> {
    type Output = S::Output;

    #[inline]
    extern "rust-call" fn call_once(self, args: Args) -> S::Output {
        Set::call(&self, args)
    }
}

impl<Args: Tuple, S: Overload<Args>> FnMut<Args> for Set<S> {
    #[inline]
    extern "rust-call" fn call_mut(&mut self, args: Args) -> S::Output {
        Set::call(self, args)
    }
}

impl<Args: Tuple, S: Overload<Args>> Fn<Args> for Set<S> {
    #[inline]
    extern "rust-call" fn call(&self, args: Args) -> S::Output {
        Set::call(self, args)
    }
}
// ANCHOR_END: impls
