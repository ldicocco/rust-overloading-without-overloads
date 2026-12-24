// harness: compile-fail E0119 extern=tupled
//! Exercise 4: a clause for everything that can be iterated.
use tupled::{Overload, overload};

// ANCHOR: code
overload! {
    pub fn count {
        (text: &str) -> usize { text.chars().count() }
    }
}

impl<I: IntoIterator> Overload<(I,)> for count {
    type Output = usize;
    fn call(&self, (items,): (I,)) -> usize {
        items.into_iter().count()
    }
}
// ANCHOR_END: code
