// harness: run
//! A trait as an overload set: one function, `split_once_at`, that accepts a
//! character, a string, an array of characters or a closure as its needle.
//!
//! Run with: `cargo run --example ch02_needle_steps`

// ANCHOR: trait
/// Something that can be searched for in a string.
trait Needle {
    /// The first match in `haystack`, as a range of byte offsets.
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)>;
}
// ANCHOR_END: trait

// ANCHOR: function
/// Split `s` around the first match of `needle`.
fn split_once_at<N: Needle>(s: &str, mut needle: N) -> Option<(&str, &str)> {
    let (start, end) = needle.find_in(s)?;
    Some((&s[..start], &s[end..]))
}
// ANCHOR_END: function

// ANCHOR: char
impl Needle for char {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        let start = haystack.find(*self)?;
        Some((start, start + self.len_utf8()))
    }
}
// ANCHOR_END: char

// ANCHOR: str
impl Needle for &str {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        let start = haystack.find(*self)?;
        Some((start, start + self.len()))
    }
}
// ANCHOR_END: str

// ANCHOR: array
/// Any one of several characters.
impl<const N: usize> Needle for [char; N] {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        haystack
            .char_indices()
            .find(|(_, c)| self.contains(c))
            .map(|(i, c)| (i, i + c.len_utf8()))
    }
}
// ANCHOR_END: array

// ANCHOR: closure
/// The first character for which the closure returns `true`.
impl<F: FnMut(char) -> bool> Needle for F {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        haystack
            .char_indices()
            .find(|&(_, c)| self(c))
            .map(|(i, c)| (i, i + c.len_utf8()))
    }
}
// ANCHOR_END: closure

fn main() {
    // ANCHOR: calls
    println!("{:?}", split_once_at("key=value", '='));
    println!("{:?}", split_once_at("key=>value", "=>"));
    println!("{:?}", split_once_at("a1b2", ['1', '2']));
    println!("{:?}", split_once_at("abc DEF", |c: char| c.is_uppercase()));
    println!("{:?}", split_once_at("no match here", '#'));
    // ANCHOR_END: calls
}
