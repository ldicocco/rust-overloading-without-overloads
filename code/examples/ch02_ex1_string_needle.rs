// harness: run
//! Exercise 2.1: two fixes for a `&String` needle.
//!
//! Run with: `cargo run --example ch02_ex1_string_needle`

trait Needle {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)>;
}

impl Needle for &str {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        let start = haystack.find(*self)?;
        Some((start, start + self.len()))
    }
}

// ANCHOR: impl
/// Fix 2: one more impl, which reuses the one for `&str`.
impl Needle for &String {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        self.as_str().find_in(haystack)
    }
}
// ANCHOR_END: impl

fn split_once_at<N: Needle>(s: &str, mut needle: N) -> Option<(&str, &str)> {
    let (start, end) = needle.find_in(s)?;
    Some((&s[..start], &s[end..]))
}

fn main() {
    // ANCHOR: calls
    let separator = String::from("=");
    println!("{:?}", split_once_at("key=value", separator.as_str())); // fix 1
    println!("{:?}", split_once_at("key=value", &separator)); // fix 2
    // ANCHOR_END: calls
}
