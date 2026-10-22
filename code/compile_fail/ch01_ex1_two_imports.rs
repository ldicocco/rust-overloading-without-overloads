// harness: compile-fail E0252
//! Exercise 1.1: two functions with the same name in two modules are fine;
//! importing both under that name into one module is not.

mod json {
    pub fn parse(s: &str) -> usize {
        s.len()
    }
}

mod toml {
    pub fn parse(s: &str) -> usize {
        s.len()
    }
}

// ANCHOR: imports
use json::parse;
use toml::parse;
// ANCHOR_END: imports

pub fn caller() -> usize {
    parse("x")
}
