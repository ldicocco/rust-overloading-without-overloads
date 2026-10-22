// harness: run
//! Exercise 4: `push` one item or many, on a generic type.
//!
//! Run with: `cargo run --example ch12_ex4_stack`

use overload_lab::{ov, overloads};

#[derive(Debug, Default)]
struct Stack<T> {
    items: Vec<T>,
}

// ANCHOR: solution
#[overloads]
impl<T> Stack<T> {
    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn push(&mut self, items: Vec<T>) {
        self.items.extend(items);
    }
}
// ANCHOR_END: solution

fn main() {
    let mut s = Stack::default();
    ov!(s.push(1));
    ov!(s.push(vec![2, 3]));
    println!("{:?}", s.items);
    let mut nested: Stack<Vec<u8>> = Stack::default();
    ov!(nested.push(vec![1, 2]));
    println!("{:?}", nested.items);
}
