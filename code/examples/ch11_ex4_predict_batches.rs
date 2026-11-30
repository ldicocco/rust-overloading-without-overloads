// harness: run
//! Exercise 11.4: predict the batches of a schedule from the signatures alone.
//!
//! Run with: `cargo run --example ch11_ex4_predict_batches`

use mini_bevy::{Component, Query, Res, ResMut, Schedule, World};

struct Health(u32);
struct Armor(u32);
impl Component for Health {}
impl Component for Armor {}
struct Difficulty(u32);
#[derive(Default)]
struct Stats(u32);

// ANCHOR: systems
fn regenerate(mut q: Query<&mut Health>) {
    for h in &mut q {
        h.0 += 1;
    }
}
fn repair(mut q: Query<&mut Armor>) {
    for a in &mut q {
        a.0 += 1;
    }
}
fn harden(mut q: Query<(&Health, &mut Armor)>, d: Res<Difficulty>) {
    for (h, a) in &mut q {
        a.0 += h.0 / d.0;
    }
}
fn count(mut q: Query<&Health>, mut stats: ResMut<Stats>) {
    stats.0 = u32::try_from(q.iter_mut().count()).unwrap_or(u32::MAX);
}
fn tune(mut d: ResMut<Difficulty>, stats: Res<Stats>) {
    d.0 = 1 + stats.0;
}
// ANCHOR_END: systems

fn main() {
    let mut world = World::new();
    world.insert_resource(Difficulty(1));
    world.insert_resource(Stats::default());
    world.spawn((Health(10), Armor(0)));

    // ANCHOR: solution
    let mut schedule = Schedule::new();
    schedule.add_systems((regenerate, repair, harden, count, tune));
    schedule.initialize(&mut world);
    for (i, batch) in schedule.batches().iter().enumerate() {
        println!("batch {i}: {}", batch.join(" | "));
    }
    // ANCHOR_END: solution
    schedule.run(&mut world);
}
