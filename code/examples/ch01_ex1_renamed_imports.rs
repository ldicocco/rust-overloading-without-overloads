// harness: run
//! Exercise 1.1: the fix: rename one import, or use paths.
//!
//! Run with: `cargo run --example ch01_ex1_renamed_imports`

mod json {
    pub fn parse(s: &str) -> String {
        format!("json({s})")
    }
}

mod toml {
    pub fn parse(s: &str) -> String {
        format!("toml({s})")
    }
}

// ANCHOR: solution
use json::parse;
use toml::parse as parse_toml;

fn main() {
    println!("{}", parse("{}"));
    println!("{}", parse_toml("a = 1"));
    println!("{}", toml::parse("b = 2")); // or a path
}
// ANCHOR_END: solution
