// harness: compile-fail E0277
//! A needle of a type that has no `Needle` impl.

pub trait Needle {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)>;
}

impl Needle for char {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        let start = haystack.find(*self)?;
        Some((start, start + self.len_utf8()))
    }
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
    let byte: u8 = b'=';
    split_once_at("key=value", byte);
}
// ANCHOR_END: caller
