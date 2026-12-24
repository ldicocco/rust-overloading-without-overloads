// harness: run
//! Chapter 20, Exercise 1: the indices of a sculpted list.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_ex1_indices`

use frunk::hlist::Sculptor;
use frunk::{HList, hlist};
use mini_bevy::short_type_name;

// ANCHOR: solution
fn indices_of<Ts, Is, L: Sculptor<Ts, Is>>(_: &L) -> String {
    short_type_name::<Is>()
}

fn main() {
    let list = hlist![1_u8, "two", 3.0_f64, '4'];
    println!("{}", indices_of::<HList![u8, &str], _, _>(&list));
    println!("{}", indices_of::<HList![char, u8], _, _>(&list));
}
// ANCHOR_END: solution
