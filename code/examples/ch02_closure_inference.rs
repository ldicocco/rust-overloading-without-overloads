// harness: run
//! A closure passed where a `Needle` is expected: its parameter type is found
//! only after its body has been checked.
//!
//! Run with: `cargo run --example ch02_closure_inference`

trait Needle {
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

fn split_once_at<N: Needle>(s: &str, mut needle: N) -> Option<(&str, &str)> {
    let (start, end) = needle.find_in(s)?;
    Some((&s[..start], &s[end..]))
}

fn main() {
    // ANCHOR: calls
    // No annotation, and only an operator in the body: accepted.
    println!("{:?}", split_once_at("abc DEF", |c| c > 'b'));
    // A method call in the body needs the type: annotate the parameter.
    println!("{:?}", split_once_at("abc DEF", |c: char| c.is_uppercase()));
    // The standard library behaves the same way.
    println!("{:?}", "abc DEF".find(|c| c > 'b'));
    // ANCHOR_END: calls
}
