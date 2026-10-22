// harness: run
//! Exercise 2.2: a slice of characters as a needle.
//!
//! Run with: `cargo run --example ch02_ex2_slice_needle`

trait Needle {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)>;
}

// ANCHOR: solution
impl Needle for &[char] {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        haystack
            .char_indices()
            .find(|(_, c)| self.contains(c))
            .map(|(i, c)| (i, i + c.len_utf8()))
    }
}
// ANCHOR_END: solution

fn split_once_at<N: Needle>(s: &str, mut needle: N) -> Option<(&str, &str)> {
    let (start, end) = needle.find_in(s)?;
    Some((&s[..start], &s[end..]))
}

fn main() {
    // ANCHOR: calls
    let separators: Vec<char> = vec![':', '='];
    println!("{:?}", split_once_at("key:value", separators.as_slice()));
    println!("{:?}", split_once_at("key=value", &separators[..]));
    // ANCHOR_END: calls
}
