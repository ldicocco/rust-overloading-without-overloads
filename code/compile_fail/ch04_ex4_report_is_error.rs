// harness: compile-fail E0119
//! Exercise 4: if `Report` implemented `std::error::Error`, the blanket
//! `From<E: Error>` impl would also cover `Report` itself, and the standard
//! library already has `impl<T> From<T> for T`.
use std::error::Error;
use std::fmt::{self, Display};

#[derive(Debug)]
pub struct Report {
    message: String,
}

impl Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

// ANCHOR: impls
impl Error for Report {}

impl<E: Error> From<E> for Report {
    fn from(error: E) -> Report {
        Report {
            message: error.to_string(),
        }
    }
}
// ANCHOR_END: impls
