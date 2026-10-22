// harness: run
//! A mock of the tower behind clap's `value_parser!`: seven sealed traits, one
//! per reference level, and a receiver with six `&`. Which level wins?
//!
//! Run with: `cargo run --example ch04_value_parser_levels`

use std::ffi::{OsStr, OsString};
use std::marker::PhantomData;
use std::path::PathBuf;
use std::str::FromStr;

// ANCHOR: infer
/// Stands for clap's `_infer_ValueParser_for<T>`: carries the target type.
pub struct Infer<T>(PhantomData<T>);

/// Stand-ins for clap's `ValueParserFactory` and `ValueEnum` traits.
pub trait Factory {}
pub trait ValueEnum {}
// ANCHOR_END: infer

// ANCHOR: levels
macro_rules! level {
    ($tr:ident, $label:literal, [$($refs:tt)*], $($bound:tt)+) => {
        pub trait $tr {
            fn value_parser(&self) -> &'static str;
        }
        impl<T> $tr for $($refs)* Infer<T>
        where
            T: $($bound)+
        {
            fn value_parser(&self) -> &'static str {
                $label
            }
        }
    };
}

level!(L6, "ValueParserFactory", [& & & & & &], Factory);
level!(L5, "ValueEnum", [& & & & &], ValueEnum);
level!(L4, "From<OsString>", [& & & &], From<OsString>);
level!(L3, "From<&OsStr>", [& & &], for<'s> From<&'s OsStr>);
level!(L2, "From<String>", [& &], From<String>);
level!(L1, "From<&str>", [&], for<'s> From<&'s str>);
level!(L0, "FromStr", [], FromStr);

macro_rules! value_parser {
    ($t:ty) => {{
        #[allow(unused_imports)]
        use $crate::{L0 as _, L1 as _, L2 as _, L3 as _, L4 as _, L5 as _, L6 as _};
        let auto = $crate::Infer::<$t>(::std::marker::PhantomData);
        (&&&&&&auto).value_parser()
    }};
}
// ANCHOR_END: levels

// ANCHOR: types
struct Port; // a factory type
impl Factory for Port {}

struct Color; // a value enum
impl ValueEnum for Color {}

struct Both; // both: which one wins?
impl Factory for Both {}
impl ValueEnum for Both {}
// ANCHOR_END: types

fn main() {
    // ANCHOR: calls
    println!("Port    -> {}", value_parser!(Port));
    println!("Color   -> {}", value_parser!(Color));
    println!("Both    -> {}", value_parser!(Both));
    println!("PathBuf -> {}", value_parser!(PathBuf));
    println!("String  -> {}", value_parser!(String));
    println!("u64     -> {}", value_parser!(u64));
    // ANCHOR_END: calls
}
