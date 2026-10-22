// harness: run
//! Exercise 17.5: two systems that conflict according to their access sets, and
//! still give the same world in either order.
//!
//! Run with: `cargo run --example ch17_ex5_conservative`

use mini_bevy::{ResMut, Schedule, World};

struct Score(u32);

// ANCHOR: solution
fn add_one(mut score: ResMut<Score>) {
    score.0 += 1;
}
fn add_two(mut score: ResMut<Score>) {
    score.0 += 2;
}
// ANCHOR_END: solution

fn new_world() -> World {
    let mut world = World::new();
    world.insert_resource(Score(5));
    world
}

fn main() {
    let mut schedule = Schedule::new();
    schedule.add_systems((add_one, add_two));
    schedule.initialize(&mut new_world());
    println!("conflicts: {:?}", schedule.conflicts());

    let mut one_two = new_world();
    one_two.run_system_once(add_one);
    one_two.run_system_once(add_two);
    let mut two_one = new_world();
    two_one.run_system_once(add_two);
    two_one.run_system_once(add_one);
    println!(
        "one then two: {}, two then one: {}",
        one_two.resource::<Score>().0,
        two_one.resource::<Score>().0
    );
}
