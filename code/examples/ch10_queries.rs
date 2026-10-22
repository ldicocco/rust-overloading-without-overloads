// harness: run
//! Queries: `Query<D>` iterates over the entities that have what `D` asks for.
//! `D` can be `&T`, `&mut T`, `Entity`, `Option<D>` or a tuple of those.
//!
//! Run with: `cargo run --example ch10_queries`

use mini_bevy::{Component, Entity, Query, World};

#[derive(Debug)]
struct Position(i32);
#[derive(Debug)]
struct Velocity(i32);
struct Name(&'static str);
impl Component for Position {}
impl Component for Velocity {}
impl Component for Name {}

// ANCHOR: systems
fn names(mut query: Query<&Name>) {
    let all: Vec<&str> = query.iter_mut().map(|name| name.0).collect();
    println!("names: {all:?}");
}

fn moving(mut query: Query<(&Name, &mut Position, &Velocity)>) {
    for (name, position, velocity) in &mut query {
        position.0 += velocity.0;
        println!("moving: {} to {}", name.0, position.0);
    }
}

fn everyone(mut query: Query<(Entity, &Name, Option<&Velocity>)>) {
    for (entity, name, velocity) in &mut query {
        println!(
            "everyone: {entity:?} {} {:?}",
            name.0,
            velocity.map(|v| v.0)
        );
    }
}

fn count(mut query: Query<()>) {
    println!("count: {} entities match `()`", query.iter_mut().count());
}
// ANCHOR_END: systems

fn main() {
    // ANCHOR: world
    let mut world = World::new();
    world.spawn((Name("ant"), Position(0), Velocity(1)));
    world.spawn((Name("rock"), Position(5)));
    world.spawn((Name("bee"), Position(1), Velocity(3)));
    world.spawn(Velocity(9)); // no name, no position
    // ANCHOR_END: world

    world.run_system_once(names);
    world.run_system_once(moving);
    world.run_system_once(everyone);
    world.run_system_once(count);
}
