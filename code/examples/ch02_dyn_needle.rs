// harness: run
//! The same overload set used at run time: needles of different types behind
//! `dyn Needle`.
//!
//! Run with: `cargo run --example ch02_dyn_needle`

trait Needle {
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

impl<F: FnMut(char) -> bool> Needle for F {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        haystack
            .char_indices()
            .find(|&(_, c)| self(c))
            .map(|(i, c)| (i, i + c.len_utf8()))
    }
}

// ANCHOR: dyn_fn
/// One copy of the function, whatever the needle's type: the call to `find_in`
/// goes through the vtable of the `dyn Needle`.
fn split_once_at_dyn<'a>(
    s: &'a str,
    needle: &mut dyn Needle,
) -> Option<(&'a str, &'a str)> {
    let (start, end) = needle.find_in(s)?;
    Some((&s[..start], &s[end..]))
}
// ANCHOR_END: dyn_fn

fn main() {
    // ANCHOR: list
    // Three needles of three different types, in one vector.
    let mut separators: Vec<Box<dyn Needle>> =
        vec![Box::new("=>"), Box::new('='), Box::new(|c: char| c == ':')];

    for line in ["mode=fast", "lhs=>rhs", "host:port", "plain"] {
        // Try each separator in turn, and stop at the first that matches.
        let split = separators
            .iter_mut()
            .find_map(|needle| split_once_at_dyn(line, needle.as_mut()));
        println!("{line:<10} -> {split:?}");
    }
    // ANCHOR_END: list
}
