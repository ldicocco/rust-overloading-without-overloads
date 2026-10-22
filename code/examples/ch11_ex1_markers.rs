// harness: run
//! Exercise 11.1: the markers of a system with input and of a closure.
//!
//! Run with: `cargo run --example ch11_ex1_markers`

use mini_bevy::{In, IntoSystem, Res, ResMut, short_type_name};

struct Time(f32);
struct Score(u32);

fn scaled(In(n): In<u32>, time: Res<Time>) -> u32 {
    (n as f32 * time.0) as u32
}

fn tag_of<In, Out, M, S: IntoSystem<In, Out, M>>(_: &S) -> String {
    short_type_name::<M>()
}

fn main() {
    // ANCHOR: solution
    println!("scaled:  {}", tag_of(&scaled));
    println!("closure: {}", tag_of(&|mut s: ResMut<Score>| s.0 += 1));
    // ANCHOR_END: solution
}
