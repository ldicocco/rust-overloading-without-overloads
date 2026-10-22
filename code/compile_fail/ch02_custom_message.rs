// harness: compile-fail E0277
//! The same mistake, with a diagnostic written by the trait's author.

// ANCHOR: attribute
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as a needle",
    label = "this is a `{Self}`, not a needle",
    note = "a needle is a `char`, a `&str`, an array of `char`s or a closure \
            `FnMut(char) -> bool`"
)]
pub trait Needle {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)>;
}
// ANCHOR_END: attribute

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

pub fn caller() {
    let byte: u8 = b'=';
    split_once_at("key=value", byte);
}
