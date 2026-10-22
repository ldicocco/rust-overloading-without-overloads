// harness: run
//! Exercise 6: `twice(f)` returns a function that applies `f` two times.
//!
//! Run with: `cargo run --example ch05_ex6_twice`

// ANCHOR: solution
/// `f` must accept its own output, so its argument and result types agree.
fn twice<F, T>(f: F) -> impl Fn(T) -> T
where
    F: Fn(T) -> T,
{
    move |x| f(f(x))
}

fn main() {
    let add_three_twice = twice(|x: i32| x + 3);
    let shout_twice = twice(|s: String| s + "!");
    let quadruple = twice(twice(|x: u64| x + x));
    println!("{}", add_three_twice(1));
    println!("{}", shout_twice("hey".to_string()));
    println!("{}", quadruple(1));
}
// ANCHOR_END: solution
