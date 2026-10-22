// harness: run
//! An exclusive system takes `&mut World`: it can do anything, so it may not
//! run at the same time as any other system.
//!
//! Run with: `cargo run --example ch11_exclusive`

use mini_bevy::{Component, Query, Res, Schedule, World};

struct Position(i32);
impl Component for Position {}
struct Wave(u32);

// ANCHOR: systems
/// Exclusive: spawns entities and changes a resource, all through `&mut World`.
fn spawn_wave(world: &mut World) {
    let wave = world.resource::<Wave>().0;
    for i in 0..wave {
        world.spawn(Position(i as i32));
    }
    world.resource_mut::<Wave>().0 += 1;
}

fn count(mut query: Query<&Position>, wave: Res<Wave>) {
    println!(
        "next wave {}: {} entities",
        wave.0,
        query.iter_mut().count()
    );
}

fn sum(mut query: Query<&Position>) {
    println!(
        "sum of positions: {}",
        query.iter_mut().map(|p| p.0).sum::<i32>()
    );
}
// ANCHOR_END: systems

fn main() {
    let mut world = World::new();
    world.insert_resource(Wave(1));

    // ANCHOR: schedule
    let mut schedule = Schedule::new();
    schedule.add_systems((count, sum, spawn_wave, count, sum));
    schedule.initialize(&mut world);
    for (i, batch) in schedule.batches().iter().enumerate() {
        println!("batch {i}: {}", batch.join(" | "));
    }
    schedule.run(&mut world);
    schedule.run(&mut world);
    // ANCHOR_END: schedule
}
