// harness: run
//! The standard library's version of the same idea: `str::find`,
//! `str::split_once` and friends take any `P: Pattern`.
//!
//! Run with: `cargo run --example ch02_std_pattern`

fn main() {
    // ANCHOR: find
    let text = "Hello, world";
    let comma = String::from(",");
    println!("{:?}", text.find('o')); // a char
    println!("{:?}", text.find("world")); // a &str
    println!("{:?}", text.find(&comma)); // a &String
    println!("{:?}", text.find(['w', 'l'])); // an array of chars
    println!("{:?}", text.find(&['x', ' '][..])); // a slice of chars
    println!("{:?}", text.find(char::is_whitespace)); // a function
    println!("{:?}", text.find(|c: char| c.is_uppercase())); // a closure
    // ANCHOR_END: find

    // ANCHOR: others
    println!("{:?}", "key=value".split_once('='));
    println!("{:?}", "--verbose--".trim_matches('-'));
    println!("{:?}", "a1b22c".split(char::is_numeric).collect::<Vec<_>>());
    // ANCHOR_END: others
}
