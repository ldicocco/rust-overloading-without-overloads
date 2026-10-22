// harness: run
//! `Local<T>` lives in the parameter's state: one value per system, kept
//! between runs. Two systems built from the same function have two states.
//!
//! Run with: `cargo run --example ch10_local_state`

use mini_bevy::{Local, ResMut, Schedule, World};

#[derive(Default)]
struct Log(Vec<String>);

// ANCHOR: counter
fn counter(mut calls: Local<u32>, mut log: ResMut<Log>) {
    *calls += 1;
    log.0.push(format!("counter has run {} time(s)", *calls));
}
// ANCHOR_END: counter

// ANCHOR: history
/// A `Local` can hold anything with a `Default`: here, what the system saw last.
fn history(mut previous: Local<Option<usize>>, mut log: ResMut<Log>) {
    let now = log.0.len();
    log.0.push(format!(
        "history: log had {now} line(s), previously {:?}",
        *previous
    ));
    *previous = Some(now);
}
// ANCHOR_END: history

fn main() {
    let mut world = World::new();
    world.insert_resource(Log::default());

    // ANCHOR: schedule
    let mut schedule = Schedule::new();
    schedule.add_systems((counter, history, counter));
    schedule.run(&mut world);
    schedule.run(&mut world);
    // ANCHOR_END: schedule

    for line in &world.resource::<Log>().0 {
        println!("{line}");
    }
}
