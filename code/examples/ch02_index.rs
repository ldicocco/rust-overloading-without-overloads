// harness: run
//! Overloading the index operator on the type of the index, the way slices do
//! with `SliceIndex`.
//!
//! Run with: `cargo run --example ch02_index`

use std::ops::{Index, Range};

// ANCHOR: text
struct Text(String);

/// The types that can index a `Text`, and what each returns.
trait TextIndex {
    fn get(self, text: &Text) -> &str;
}

/// One byte position: the character that starts there.
impl TextIndex for usize {
    fn get(self, text: &Text) -> &str {
        let c = text.0[self..].chars().next().expect("index out of bounds");
        &text.0[self..self + c.len_utf8()]
    }
}

/// A range of byte positions.
impl TextIndex for Range<usize> {
    fn get(self, text: &Text) -> &str {
        &text.0[self]
    }
}

/// A substring: its first occurrence.
impl TextIndex for &str {
    fn get(self, text: &Text) -> &str {
        let start = text.0.find(self).expect("substring not found");
        &text.0[start..start + self.len()]
    }
}

/// One `Index` impl covers them all.
impl<I: TextIndex> Index<I> for Text {
    type Output = str;
    fn index(&self, i: I) -> &str {
        i.get(self)
    }
}
// ANCHOR_END: text

fn main() {
    // ANCHOR: calls
    let t = Text("hello world".to_string());
    println!("{:?} {:?} {:?}", &t[4], &t[0..5], &t["wor"]);
    // ANCHOR_END: calls
}
