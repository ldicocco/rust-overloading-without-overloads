// harness: run
//! The scheduler knows what every system reads and writes before running any of
//! them: the signatures are enough. None of these systems ever runs.
//!
//! Run with: `cargo run --example ch17_static_analysis`

use mini_bevy::{Component, Query, Res, ResMut, Schedule, World};

struct Position;
struct Velocity;
impl Component for Position {}
impl Component for Velocity {}

struct Time;
struct Score;

// ANCHOR: systems
fn movement(_: Query<(&mut Position, &Velocity)>) {
    unreachable!("this example never runs a system")
}
fn gravity(_: Query<&mut Velocity>) {
    unreachable!()
}
fn tick(_: ResMut<Time>) {
    unreachable!()
}
fn scoring(_: ResMut<Score>, _: Res<Time>) {
    unreachable!()
}
fn render(_: Query<&Position>, _: Res<Score>) {
    unreachable!()
}
fn audit(_: Res<Time>, _: Res<Score>) {
    unreachable!()
}
// ANCHOR_END: systems

fn main() {
    // ANCHOR: main
    let mut world = World::new();
    world.insert_resource(Time);
    world.insert_resource(Score);

    let mut schedule = Schedule::new();
    schedule.add_systems((movement, gravity, tick, scoring, render, audit));
    schedule.initialize(&mut world); // records accesses; runs nothing

    println!("conflicts:");
    for (a, b, data) in schedule.conflicts() {
        println!("  {a:<8} {b:<8} on {}", data.join(", "));
    }
    println!("batches:");
    for (i, batch) in schedule.batches().iter().enumerate() {
        println!("  {i}: {}", batch.join(" | "));
    }
    // ANCHOR_END: main
}
