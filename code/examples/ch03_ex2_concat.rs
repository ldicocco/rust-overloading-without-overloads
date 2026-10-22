// harness: run
//! Exercise 3.2: summing strings, which `total` cannot do.
//!
//! Run with: `cargo run --example ch03_ex2_concat`

// ANCHOR: solution
fn concat_all(items: &[String]) -> String {
    // `acc + s` is `String + &String`. There is only one impl, `Add<&str>
    // for String`, so the right-hand side is expected to be a `&str`, and the
    // `&String` is coerced to it.
    items.iter().fold(String::new(), |acc, s| acc + s)
}
// ANCHOR_END: solution

fn main() {
    let parts = ["over".to_string(), "load".to_string(), "ing".to_string()];
    println!("{}", concat_all(&parts));
}
