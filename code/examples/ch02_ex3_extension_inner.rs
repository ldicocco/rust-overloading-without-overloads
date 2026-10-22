// harness: run
//! Exercise 2.3: `extension_of` with the inner-function trick.
//!
//! Run with: `cargo run --example ch02_ex3_extension_inner`

use std::path::{Path, PathBuf};

// ANCHOR: solution
fn extension_of<P: AsRef<Path>>(path: P) -> Option<String> {
    fn inner(path: &Path) -> Option<String> {
        let ext = path.extension()?;
        Some(ext.to_string_lossy().into_owned())
    }
    inner(path.as_ref())
}
// ANCHOR_END: solution

fn main() {
    println!("{:?}", extension_of("notes.txt"));
    println!("{:?}", extension_of(PathBuf::from("main.rs")));
}
