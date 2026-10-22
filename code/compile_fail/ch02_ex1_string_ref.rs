// harness: compile-fail E0277
//! Exercise 2.1: a `&String` is not a `&str` when the parameter is generic.

pub trait Needle {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)>;
}

impl Needle for &str {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        let start = haystack.find(*self)?;
        Some((start, start + self.len()))
    }
}

pub fn split_once_at<N: Needle>(s: &str, mut needle: N) -> Option<(&str, &str)> {
    let (start, end) = needle.find_in(s)?;
    Some((&s[..start], &s[end..]))
}

// ANCHOR: caller
pub fn caller() {
    let separator = String::from("=");
    split_once_at("key=value", &separator);
}
// ANCHOR_END: caller
