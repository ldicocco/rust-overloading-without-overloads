// harness: run
//! Autoref-based specialization: `describe!(x)` formats `x` with `Display` if
//! its type implements `Display`, else with `Debug`, else prints its type name.
//!
//! Run with: `cargo run --example ch04_describe_tiers`

use std::any::type_name;
use std::fmt::{Debug, Display};

// ANCHOR: wrapper
/// The wrapper that the tiers are implemented for.
pub struct W<T>(pub T);
// ANCHOR_END: wrapper

// ANCHOR: tiers
/// Tier 1: the value implements `Display`.
pub trait ViaDisplay {
    fn describe(&self) -> String;
}
impl<T: Display> ViaDisplay for &W<T> {
    fn describe(&self) -> String {
        format!("Display  {}", self.0)
    }
}

/// Tier 2: the value implements `Debug`.
pub trait ViaDebug {
    fn describe(&self) -> String;
}
impl<T: Debug> ViaDebug for &&W<T> {
    fn describe(&self) -> String {
        format!("Debug    {:?}", self.0)
    }
}

/// Tier 3: anything.
pub trait ViaTypeName {
    fn describe(&self) -> String;
}
impl<T> ViaTypeName for W<T> {
    fn describe(&self) -> String {
        format!("TypeName {}", type_name::<T>())
    }
}
// ANCHOR_END: tiers

// ANCHOR: macro
/// The receiver must be written as `&&W(x)` at the call site, with all three
/// traits in scope: that is why this has to be a macro.
macro_rules! describe {
    ($x:expr) => {{
        #[allow(unused_imports)]
        use $crate::{ViaDebug as _, ViaDisplay as _, ViaTypeName as _};
        (&&$crate::W($x)).describe()
    }};
}
// ANCHOR_END: macro

// ANCHOR: types
/// Implements `Debug` but not `Display`.
#[derive(Debug)]
#[allow(dead_code)] // the fields are only read through `Debug`
struct Point {
    x: i32,
    y: i32,
}

/// Implements neither.
struct Opaque;
// ANCHOR_END: types

fn main() {
    // ANCHOR: calls
    println!("{}", describe!(42));
    println!("{}", describe!("hi"));
    println!("{}", describe!(vec![1, 2, 3]));
    println!("{}", describe!(Point { x: 1, y: 2 }));
    println!("{}", describe!(Opaque));
    // ANCHOR_END: calls
}
