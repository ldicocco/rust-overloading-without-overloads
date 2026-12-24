//! Overload sets.

use tupled::{Overload, Set, call, overload};

overload! {
    /// Describes its arguments.
    pub fn describe {
        () -> &'static str { "nothing" }
        (n: i32) -> String { format!("int {n}") }
        (s: &str) -> String { format!("str {s}") }
        (a: i32, b: &str) -> (i32, usize) { (a, b.len()) }
        (_flag: bool) {}
        /// Not in this build.
        #[cfg(any())]
        (n: i32) -> Missing { n }
    }
}

mod shapes {
    tupled::overload! {
        /// The attributes of a set are for all of it.
        #[allow(unused_variables)]
        pub fn area {
            (side: f64) -> f64 { side * side }
            (w: f64, h: f64, unused: ()) -> f64 { w * h }
        }
    }
    tupled::overload! {
        #[cfg(any())]
        pub fn absent {
            (n: Missing) -> Missing { n }
        }
    }
    tupled::overload! {
        #[deprecated]
        #[allow(deprecated)]
        pub fn old {
            () -> u8 { 1 }
        }
    }
}

#[test]
fn clauses_differ_in_arity_types_and_result() {
    assert_eq!(call!(describe()), "nothing");
    assert_eq!(call!(describe(7)), "int 7");
    assert_eq!(call!(describe("x")), "str x");
    assert_eq!(call!(describe(1, "abc",)), (1, 3));
    let () = call!(describe(true));
}

#[test]
fn a_set_by_its_path() {
    assert_eq!(call!((shapes::area)(3.0)), 9.0);
    assert_eq!(call!((shapes::area)(3.0, 2.0, ())), 6.0);
}

#[test]
fn an_imported_set() {
    use shapes::area;
    assert_eq!(call!(area(3.0)), 9.0);
}

#[test]
#[expect(deprecated)]
fn a_deprecated_set() {
    assert_eq!(call!((shapes::old)()), 1);
}

/// A set with state, without the macro.
struct Scaled(f64);

impl Overload<(f64,)> for Scaled {
    type Output = f64;
    fn call(&self, (x,): (f64,)) -> f64 {
        self.0 * x
    }
}
impl Overload<(f64, f64)> for Scaled {
    type Output = (f64, f64);
    fn call(&self, (x, y): (f64, f64)) -> (f64, f64) {
        (self.0 * x, self.0 * y)
    }
}

#[test]
fn a_set_with_state() {
    let double = Set::new(Scaled(2.0));
    assert_eq!(call!(double(1.5)), 3.0);
    assert_eq!(call!(double(1.0, 2.0)), (2.0, 4.0));
}
