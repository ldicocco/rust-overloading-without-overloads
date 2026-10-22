// harness: run
//! Autoref specialization sees the bounds a generic function declares, not the
//! traits its type argument happens to implement.
//!
//! Run with: `cargo run --example ch04_generic_limit`

use std::any::type_name;
use std::fmt::{Debug, Display};

pub struct W<T>(pub T);

pub trait ViaDisplay {
    fn describe(&self) -> String;
}
impl<T: Display> ViaDisplay for &W<T> {
    fn describe(&self) -> String {
        format!("Display  {}", self.0)
    }
}

pub trait ViaDebug {
    fn describe(&self) -> String;
}
impl<T: Debug> ViaDebug for &&W<T> {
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
        use $crate::{ViaDebug as _, ViaDisplay as _, ViaTypeName as _};
        (&&$crate::W($x)).describe()
    }};
}

// ANCHOR: generic
/// Inside this body, all the compiler knows about `T` is `T: Debug`.
fn describe_debug<T: Debug>(x: T) -> String {
    describe!(x)
}

/// And here it knows nothing at all.
fn describe_any<T>(x: T) -> String {
    describe!(x)
}
// ANCHOR_END: generic

fn main() {
    // ANCHOR: calls
    println!("direct:          {}", describe!("hi"));
    println!("describe_debug:  {}", describe_debug("hi"));
    println!("describe_any:    {}", describe_any("hi"));
    // ANCHOR_END: calls
}
