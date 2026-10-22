// harness: run
//! Exercise 10.4: which entities does each query visit?
//!
//! Run with: `cargo run --example ch10_ex4_query_predictions`

use mini_bevy::{Component, Entity, Query, World};

struct Position(i32);
struct Velocity(i32);
struct Name(&'static str);
impl Component for Position {}
impl Component for Velocity {}
impl Component for Name {}

// ANCHOR: solution
fn with_optional_velocity(mut query: Query<(Entity, Option<&Velocity>)>) {
    let seen: Vec<_> = query
        .iter_mut()
        .map(|(e, v)| (e.0, v.map(|v| v.0)))
        .collect();
    println!("(Entity, Option<&Velocity>): {seen:?}");
}

fn named_and_moving(mut query: Query<(&Name, &Velocity)>) {
    let seen: Vec<_> = query.iter_mut().map(|(n, v)| (n.0, v.0)).collect();
    println!("(&Name, &Velocity): {seen:?}");
}

fn positions_only(mut query: Query<&Position>) {
    let seen: Vec<_> = query.iter_mut().map(|p| p.0).collect();
    println!("&Position: {seen:?}");
}
// ANCHOR_END: solution

fn main() {
    let mut world = World::new();
    world.spawn((Name("ant"), Position(0), Velocity(1)));
    world.spawn((Name("rock"), Position(5)));
    world.spawn((Name("bee"), Position(1), Velocity(3)));
    world.spawn(Velocity(9));

    world.run_system_once(with_optional_velocity);
    world.run_system_once(named_and_moving);
    world.run_system_once(positions_only);
}
