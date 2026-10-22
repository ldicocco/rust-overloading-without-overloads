// harness: run
//! The world stores resources (one value per type) and entities (rows of
//! components). `spawn` accepts one component or a tuple of bundles, nested as
//! deeply as you like.
//!
//! Run with: `cargo run --example ch10_world_and_bundles`

use mini_bevy::{Component, World};

#[derive(Debug)]
struct Position(i32, i32);
#[derive(Debug)]
struct Health(u32);
#[derive(Debug)]
struct Name(&'static str);
impl Component for Position {}
impl Component for Health {}
impl Component for Name {}

struct Gravity(f32);

fn main() {
    let mut world = World::new();

    // ANCHOR: resources
    world.insert_resource(Gravity(9.8));
    world.resource_mut::<Gravity>().0 = 1.6;
    println!("gravity = {}", world.resource::<Gravity>().0);
    // ANCHOR_END: resources

    // ANCHOR: spawn
    let a = world.spawn(Name("a")); //                            one component
    let b = world.spawn((Name("b"), Position(1, 2))); //           a tuple
    let c = world.spawn((Name("c"), (Position(3, 4), Health(9)))); // a nested tuple
    let d = world.spawn(()); //                                    the empty bundle
    // ANCHOR_END: spawn

    for e in [a, b, c, d] {
        println!(
            "{e:?}: name {:?}, position {:?}, health {:?}",
            world.get::<Name>(e).map(|n| n.0),
            world.get::<Position>(e).map(|p| (p.0, p.1)),
            world.get::<Health>(e).map(|h| h.0),
        );
    }
    println!("{} entities", world.entity_count());
}
