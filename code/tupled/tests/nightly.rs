//! Call syntax for overload sets. Runs with `--features nightly` only.
#![cfg(feature = "nightly")]

use tupled::overload;

overload! {
    fn size {
        (s: &str) -> usize { s.len() }
        (w: u32, h: u32) -> u32 { w * h }
        () -> &'static str { "none" }
    }
}

#[test]
fn sets_are_callable() {
    assert_eq!(size("abc"), 3);
    assert_eq!(size(3, 4), 12);
    assert_eq!(size(), "none");
}

#[test]
fn sets_are_functions() {
    assert_eq!(["a", "bc"].map(size), [1, 2]);
    // The other call styles still work.
    assert_eq!(tupled::call!(size("abc")), 3);
}
