// harness: run
//! From access sets to batches: the schedule groups consecutive systems that
//! do not conflict, and lists every conflicting pair.
//!
//! Run with: `cargo run --example ch11_batches`

use mini_bevy::{Component, Query, Res, ResMut, Schedule, World};

struct Position(f32);
struct Velocity(f32);
impl Component for Position {}
impl Component for Velocity {}
struct Time(f32);
struct Score(u32);

// ANCHOR: systems
fn tick(mut time: ResMut<Time>) {
    time.0 += 0.5;
}
fn movement(mut query: Query<(&mut Position, &Velocity)>, time: Res<Time>) {
    for (p, v) in &mut query {
        p.0 += v.0 * time.0;
    }
}
fn award(mut score: ResMut<Score>, time: Res<Time>) {
    score.0 += time.0 as u32;
}
fn steer(mut query: Query<&mut Velocity>) {
    for v in &mut query {
        v.0 *= 0.9;
    }
}
fn show_score(score: Res<Score>) {
    let _ = score.0;
}
fn show_positions(mut query: Query<&Position>) {
    let _ = query.iter_mut().count();
}
// ANCHOR_END: systems

fn main() {
    let mut world = World::new();
    world.insert_resource(Time(0.0));
    world.insert_resource(Score(0));
    world.spawn((Position(0.0), Velocity(1.0)));

    // ANCHOR: schedule
    let mut schedule = Schedule::new();
    schedule.add_systems((tick, movement, award, steer, show_score, show_positions));
    schedule.initialize(&mut world);

    for (i, batch) in schedule.batches().iter().enumerate() {
        println!("batch {i}: {}", batch.join(" | "));
    }
    for (a, b, data) in schedule.conflicts() {
        println!("{a} and {b} conflict on {}", data.join(", "));
    }
    // ANCHOR_END: schedule
    schedule.run(&mut world);
}
