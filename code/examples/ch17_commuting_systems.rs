// harness: run
//! Systems whose accesses are compatible give the same world in either order;
//! systems that conflict may not.
//!
//! Run with: `cargo run --example ch17_commuting_systems`

use mini_bevy::{IntoSystem, ResMut, Schedule, World};

struct Time(u32);
struct Score(u32);

// ANCHOR: systems
fn advance_time(mut time: ResMut<Time>) {
    time.0 += 1;
}
fn double_score(mut score: ResMut<Score>) {
    score.0 *= 2;
}
fn add_bonus(mut score: ResMut<Score>) {
    score.0 += 10;
}
// ANCHOR_END: systems

fn new_world() -> World {
    let mut world = World::new();
    world.insert_resource(Time(0));
    world.insert_resource(Score(5));
    world
}

fn state(world: &World) -> String {
    format!(
        "time {}, score {}",
        world.resource::<Time>().0,
        world.resource::<Score>().0
    )
}

// ANCHOR: both_orders
/// Run `a` then `b` on one world and `b` then `a` on another, and compare.
fn both_orders<MA, MB>(
    a: impl IntoSystem<(), (), MA> + Copy,
    b: impl IntoSystem<(), (), MB> + Copy,
) -> (String, String) {
    let mut ab = new_world();
    ab.run_system_once(a);
    ab.run_system_once(b);
    let mut ba = new_world();
    ba.run_system_once(b);
    ba.run_system_once(a);
    (state(&ab), state(&ba))
}

/// What the access sets say about running `a` and `b` together.
fn verdict<MA, MB>(
    a: impl IntoSystem<(), (), MA>,
    b: impl IntoSystem<(), (), MB>,
) -> String {
    let mut schedule = Schedule::new();
    schedule.add_systems((a, b));
    schedule.initialize(&mut new_world());
    match schedule.conflicts().first() {
        None => "compatible".to_string(),
        Some((_, _, data)) => format!("conflict on {}", data.join(", ")),
    }
}
// ANCHOR_END: both_orders

fn main() {
    // ANCHOR: main
    let (ab, ba) = both_orders(advance_time, double_score);
    println!(
        "advance_time, double_score: {}",
        verdict(advance_time, double_score)
    );
    println!("  one order:   {ab}");
    println!("  other order: {ba}");

    let (ab, ba) = both_orders(double_score, add_bonus);
    println!(
        "double_score, add_bonus:    {}",
        verdict(double_score, add_bonus)
    );
    println!("  one order:   {ab}");
    println!("  other order: {ba}");
    // ANCHOR_END: main
}
