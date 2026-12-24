// harness: run
//! `def!` (function_overloading 1.0.0): the same construction with
//! `macro_rules!`. Clauses may return different types, one argument needs no
//! tuple, and the bodies receive references.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_function_overloading`

use function_overloading::def;

// ANCHOR: def
def! {
    describe;
    fn (n: i32) -> String {
        format!("int {n}")
    };
    fn (s: &'static str) -> usize {
        s.len()
    };
    fn (words: Vec<String>, separator: char) -> String {
        // Not the declared types: `words` is a `&Vec<String>` here, and
        // `separator` a `&char`.
        words.join(&separator.to_string())
    }
}
// ANCHOR_END: def

fn main() {
    // ANCHOR: calls
    println!("{}", describe(7));
    println!("{}", describe("seven"));
    println!(
        "{}",
        describe((vec!["a".to_string(), "b".to_string()], '-'))
    );
    // ANCHOR_END: calls
}
