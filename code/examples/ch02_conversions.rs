// harness: run
//! Conversion traits used as overloading: one parameter that accepts several
//! types, because each of them converts into what the function needs.
//!
//! Run with: `cargo run --example ch02_conversions`

use std::borrow::Cow;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

// ANCHOR: into
/// Takes ownership of a `String`, whatever the caller has.
fn greeting(name: impl Into<String>) -> String {
    let mut name: String = name.into();
    name.insert_str(0, "Hello, ");
    name
}
// ANCHOR_END: into

// ANCHOR: asref
/// Only needs to look at a `&str`.
fn shout<S: AsRef<str>>(text: S) -> String {
    text.as_ref().to_uppercase()
}

/// Only needs to look at a `&Path`.
fn extension_of<P: AsRef<Path>>(path: P) -> Option<String> {
    let ext = path.as_ref().extension()?;
    Some(ext.to_string_lossy().into_owned())
}
// ANCHOR_END: asref

fn main() {
    // ANCHOR: calls
    let owned = String::from("Ada");
    println!("{}", greeting("Grace")); // &str: allocates a String
    println!("{}", greeting(owned.clone())); // String: moved, no allocation
    println!("{}", greeting(Cow::Borrowed("Edsger"))); // Cow<str>
    println!("{}", greeting('X')); // even a char: String: From<char>

    println!("{}", shout("quiet")); // &str
    println!("{}", shout(&owned)); // &String
    println!("{}", shout(owned)); // String

    println!("{:?}", extension_of("notes.txt")); // &str
    println!("{:?}", extension_of(String::from("main.rs"))); // String
    println!("{:?}", extension_of(PathBuf::from("/tmp/archive.tar.gz"))); // PathBuf
    println!("{:?}", extension_of(OsString::from("README"))); // OsString
    println!("{:?}", extension_of(Path::new("Cargo.toml"))); // &Path
    // ANCHOR_END: calls
}
