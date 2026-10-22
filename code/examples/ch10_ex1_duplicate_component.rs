// harness: run
//! Exercise 10.1: a bundle that contains the same component type twice.
//!
//! Run with: `cargo run --example ch10_ex1_duplicate_component`

use mini_bevy::{Component, World};

struct Health(u32);
struct Name(&'static str);
impl Component for Health {}
impl Component for Name {}

fn main() {
    // ANCHOR: solution
    let mut world = World::new();
    let e = world.spawn((Health(1), (Name("x"), Health(2))));
    // `Bundle::insert` inserts the elements left to right, depth first, and
    // `World::insert` replaces a component the entity already has.
    println!("health = {}", world.get::<Health>(e).unwrap().0);
    println!("name = {}", world.get::<Name>(e).unwrap().0);
    // ANCHOR_END: solution
}
