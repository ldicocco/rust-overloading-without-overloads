// harness: run
//! Exercise 2: a fourth tier, above `Display`, for errors. It needs one more
//! level, so the receiver gets one more `&`.
//!
//! Run with: `cargo run --example ch04_ex2_error_tier`

use std::any::type_name;
use std::error::Error;
use std::fmt::{Debug, Display};

pub struct W<T>(pub T);

// ANCHOR: solution
/// The new top tier: with the receiver `&&&W(x)`, the by-value step looks for
/// impls on `&&W<T>` first.
pub trait ViaError {
    fn describe(&self) -> String;
}
impl<T: Error> ViaError for &&W<T> {
    fn describe(&self) -> String {
        let source = self
            .0
            .source()
            .map_or("none".to_string(), ToString::to_string);
        format!("Error    {} (source: {source})", self.0)
    }
}

/// The old tiers move down one level each.
pub trait ViaDisplay {
    fn describe(&self) -> String;
}
impl<T: Display> ViaDisplay for &&&W<T> {
    fn describe(&self) -> String {
        format!("Display  {}", self.0)
    }
}

pub trait ViaDebug {
    fn describe(&self) -> String;
}
impl<T: Debug> ViaDebug for &W<T> {
    fn describe(&self) -> String {
        format!("Debug    {:?}", self.0)
    }
}

pub trait ViaTypeName {
    fn describe(&self) -> String;
}
impl<T> ViaTypeName for W<T> {
    fn describe(&self) -> String {
        format!("TypeName {}", type_name::<T>())
    }
}

macro_rules! describe {
    ($x:expr) => {{
        #[allow(unused_imports)]
        use $crate::{ViaDebug as _, ViaDisplay as _, ViaError as _, ViaTypeName as _};
        (&&&$crate::W($x)).describe()
    }};
}
// ANCHOR_END: solution

struct Opaque;

fn main() {
    println!("{}", describe!("x".parse::<i32>().unwrap_err()));
    println!("{}", describe!(42));
    println!("{}", describe!(vec![1, 2]));
    println!("{}", describe!(Opaque));
}
