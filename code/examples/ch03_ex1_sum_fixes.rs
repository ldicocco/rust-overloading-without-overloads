// harness: run
//! Exercise 3.1: three ways to say what `sum` should produce.
//!
//! Run with: `cargo run --example ch03_ex1_sum_fixes`

fn mean(total: f64, n: usize) -> f64 {
    total / n as f64
}

fn main() {
    // ANCHOR: solution
    let items = [1, 2, 3];
    let a: i32 = items.iter().sum(); // an annotation
    let b = [1, 2, 3].iter().sum::<i64>(); // a turbofish (on a fresh array)
    let c = mean(items.iter().map(|&i| f64::from(i)).sum(), items.len()); // a parameter
    println!("{a} {b} {c}");
    // ANCHOR_END: solution
}
