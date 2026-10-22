// harness: compile-fail E0282
//! A method call on a closure parameter whose type is not known yet.

pub trait Needle {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)>;
}

impl Needle for char {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        let start = haystack.find(*self)?;
        Some((start, start + self.len_utf8()))
    }
}

impl<F: FnMut(char) -> bool> Needle for F {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        haystack
            .char_indices()
            .find(|&(_, c)| self(c))
            .map(|(i, c)| (i, i + c.len_utf8()))
    }
}

pub fn split_once_at<N: Needle>(s: &str, mut needle: N) -> Option<(&str, &str)> {
    let (start, end) = needle.find_in(s)?;
    Some((&s[..start], &s[end..]))
}

// ANCHOR: caller
pub fn caller() -> Option<(&'static str, &'static str)> {
    split_once_at("abc DEF", |c| c.is_uppercase())
}
// ANCHOR_END: caller
