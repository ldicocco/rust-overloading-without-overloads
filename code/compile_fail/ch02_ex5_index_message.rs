// harness: compile-fail E0277
//! Exercise 2.5: a custom message for an index of the wrong type.

use std::ops::{Index, Range};

pub struct Text(pub String);

// ANCHOR: attribute
#[diagnostic::on_unimplemented(
    message = "a `Text` cannot be indexed by `{Self}`",
    label = "not a text index",
    note = "index a `Text` with a `usize`, a `Range<usize>` or a `&str`"
)]
pub trait TextIndex {
    fn get(self, text: &Text) -> &str;
}
// ANCHOR_END: attribute

impl TextIndex for usize {
    fn get(self, text: &Text) -> &str {
        &text.0[self..self + 1]
    }
}

impl TextIndex for Range<usize> {
    fn get(self, text: &Text) -> &str {
        &text.0[self]
    }
}

impl<I: TextIndex> Index<I> for Text {
    type Output = str;
    fn index(&self, i: I) -> &str {
        i.get(self)
    }
}

// ANCHOR: caller
pub fn caller(text: &Text) -> &str {
    &text[1.5]
}
// ANCHOR_END: caller
