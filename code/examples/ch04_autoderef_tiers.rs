// harness: run
//! Any number of tiers: methods that take `self` by value, implemented for
//! `&&&W`, `&&W`, `&W` and `W`, are tried in exactly that order when the
//! receiver is `&&&W(..)`: one tier per dereference.
//!
//! Run with: `cargo run --example ch04_autoderef_tiers`

use std::any::type_name;
use std::error::Error;
use std::fmt::{Debug, Display};

// ANCHOR: wrapper
/// Holds a reference, so that it is `Copy`: every tier takes `self` by value,
/// and the last tier receives a `W` read out from behind references.
pub struct W<'a, T>(pub &'a T);

impl<T> Clone for W<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for W<'_, T> {}
// ANCHOR_END: wrapper

// ANCHOR: tiers
pub trait TierError {
    fn tier(self) -> String;
}
impl<T: Error> TierError for &&&W<'_, T> {
    fn tier(self) -> String {
        let cause = self
            .0
            .source()
            .map_or("none".to_string(), ToString::to_string);
        format!("1 Error    {} (source: {cause})", self.0)
    }
}

pub trait TierDisplay {
    fn tier(self) -> String;
}
impl<T: Display> TierDisplay for &&W<'_, T> {
    fn tier(self) -> String {
        format!("2 Display  {}", self.0)
    }
}

pub trait TierDebug {
    fn tier(self) -> String;
}
impl<T: Debug> TierDebug for &W<'_, T> {
    fn tier(self) -> String {
        format!("3 Debug    {:?}", self.0)
    }
}

pub trait TierAny {
    fn tier(self) -> String;
}
impl<T> TierAny for W<'_, T> {
    fn tier(self) -> String {
        format!("4 TypeName {}", type_name::<T>())
    }
}

macro_rules! tier {
    ($x:expr) => {{
        #[allow(unused_imports)]
        use $crate::{TierAny as _, TierDebug as _, TierDisplay as _, TierError as _};
        (&&&$crate::W(&$x)).tier()
    }};
}
// ANCHOR_END: tiers

struct Opaque;

fn main() {
    // ANCHOR: calls
    let parse_error = "x1".parse::<u8>().unwrap_err();
    println!("{}", tier!(parse_error));
    println!("{}", tier!(3.5));
    println!("{}", tier!(Some(3.5)));
    println!("{}", tier!(Opaque));
    // ANCHOR_END: calls
}
