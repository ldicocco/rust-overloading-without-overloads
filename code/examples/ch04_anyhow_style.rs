// harness: run
//! A miniature of the dispatch in anyhow's `anyhow!` macro: a value that is a
//! `std::error::Error` keeps its source chain; any other value that is only
//! `Display + Debug` becomes a plain message.
//!
//! Run with: `cargo run --example ch04_anyhow_style`

use std::error::Error;
use std::fmt::{self, Debug, Display};
use std::num::ParseIntError;

// ANCHOR: report
/// Our error type. Like `anyhow::Error`, it does *not* implement
/// `std::error::Error`; if it did, the `From` impl below would overlap with
/// the standard library's `impl<T> From<T> for T`.
#[derive(Debug)]
pub struct Report {
    message: String,
    chain: Vec<String>,
}

impl Report {
    fn from_message(message: impl Display) -> Report {
        Report {
            message: message.to_string(),
            chain: Vec::new(),
        }
    }
}

impl<E: Error> From<E> for Report {
    fn from(error: E) -> Report {
        // Each cause's `source()` is the next cause, until there is none.
        let chain = std::iter::successors(error.source(), |&cause| cause.source())
            .map(ToString::to_string)
            .collect();
        Report {
            message: error.to_string(),
            chain,
        }
    }
}

impl Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)?;
        for cause in &self.chain {
            write!(f, " (caused by: {cause})")?;
        }
        Ok(())
    }
}
// ANCHOR_END: report

// ANCHOR: kinds
/// Higher priority: the value converts into a `Report` (it is an `Error`).
pub struct Trait;
pub trait TraitKind: Sized {
    fn report_kind(&self) -> Trait {
        Trait
    }
}
impl<E: Into<Report>> TraitKind for E {}
impl Trait {
    pub fn new(self, error: impl Into<Report>) -> Report {
        error.into()
    }
}

/// Lower priority: it needs one more autoref. Any `Display + Debug` value.
pub struct Adhoc;
pub trait AdhocKind: Sized {
    fn report_kind(&self) -> Adhoc {
        Adhoc
    }
}
impl<T: ?Sized + Display + Debug> AdhocKind for &T {}
impl Adhoc {
    pub fn new(self, message: impl Display) -> Report {
        Report::from_message(message)
    }
}

/// `report!(value)` expands to `(&value).report_kind().new(value)`.
macro_rules! report {
    ($value:expr) => {{
        #[allow(unused_imports)]
        use $crate::{AdhocKind as _, TraitKind as _};
        match $value {
            value => (&value).report_kind().new(value),
        }
    }};
}
// ANCHOR_END: kinds

// ANCHOR: config_error
/// An error with a source.
#[derive(Debug)]
struct ConfigError {
    key: &'static str,
    cause: ParseIntError,
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid value for `{}`", self.key)
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}
// ANCHOR_END: config_error

fn main() {
    // ANCHOR: calls
    let cause = "8o".parse::<u16>().unwrap_err();
    println!("{}", report!(ConfigError { key: "port", cause }));
    println!("{}", report!("disk almost full"));
    println!("{}", report!(format!("{} retries left", 3)));
    println!("{}", report!(404));
    // ANCHOR_END: calls
}
