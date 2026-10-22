// harness: run
//! Every impl is a rule. To use a trait, the compiler combines rules into a
//! proof, and we can make each rule print itself to see the proof it built.
//!
//! Run with: `cargo run --example ch16_proofs_as_values`

use mini_bevy::short_type_name;

// ANCHOR: trait
pub trait Show {
    fn show(&self) -> String;

    /// The proof that `Self: Show`, one line per rule used.
    fn proof(depth: usize, lines: &mut Vec<String>);
}

/// One line of a proof: the goal, and the rule that proves it.
fn step<T: ?Sized>(depth: usize, rule: &str, lines: &mut Vec<String>) {
    let goal = format!("{}Show({})", "  ".repeat(depth), short_type_name::<T>());
    lines.push(format!("{goal:<28} by {rule}"));
}
// ANCHOR_END: trait

// ANCHOR: rules
// Facts: rules without conditions.
impl Show for i32 {
    fn show(&self) -> String {
        self.to_string()
    }
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(i32)", lines);
    }
}

impl Show for String {
    fn show(&self) -> String {
        format!("{self:?}")
    }
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(String)", lines);
    }
}

// Rules with conditions: the `where` clause becomes the premises.
impl<T: Show> Show for Vec<T> {
    fn show(&self) -> String {
        let items: Vec<String> = self.iter().map(Show::show).collect();
        format!("[{}]", items.join(", "))
    }
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(Vec<T>) if Show(T)", lines);
        T::proof(depth + 1, lines);
    }
}

impl<A: Show, B: Show> Show for (A, B) {
    fn show(&self) -> String {
        format!("({}, {})", self.0.show(), self.1.show())
    }
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show((A, B)) if Show(A), Show(B)", lines);
        A::proof(depth + 1, lines);
        B::proof(depth + 1, lines);
    }
}
// ANCHOR_END: rules

fn main() {
    // ANCHOR: main
    let value = vec![(1, "one".to_string()), (2, "two".to_string())];
    println!("{}", value.show());

    let mut lines = Vec::new();
    <Vec<(i32, String)> as Show>::proof(0, &mut lines);
    for line in lines {
        println!("{line}");
    }
    // ANCHOR_END: main
}
