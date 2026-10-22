// harness: run
//! Exercise 16.2: a rule for `Option<T>`, and the proof for `Option<Vec<i32>>`.
//!
//! Run with: `cargo run --example ch16_ex2_option_rule`

use mini_bevy::short_type_name;

pub trait Show {
    fn proof(depth: usize, lines: &mut Vec<String>);
}

fn step<T: ?Sized>(depth: usize, rule: &str, lines: &mut Vec<String>) {
    let goal = format!("{}Show({})", "  ".repeat(depth), short_type_name::<T>());
    lines.push(format!("{goal:<28} by {rule}"));
}

impl Show for i32 {
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(i32)", lines);
    }
}

impl<T: Show> Show for Vec<T> {
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(Vec<T>) if Show(T)", lines);
        T::proof(depth + 1, lines);
    }
}

// ANCHOR: solution
impl<T: Show> Show for Option<T> {
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(Option<T>) if Show(T)", lines);
        T::proof(depth + 1, lines);
    }
}
// ANCHOR_END: solution

fn main() {
    let mut lines = Vec::new();
    <Option<Vec<i32>> as Show>::proof(0, &mut lines);
    for line in lines {
        println!("{line}");
    }
}
