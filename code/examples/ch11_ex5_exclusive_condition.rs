// harness: run
//! Exercise 11.5: a run condition written as an exclusive function.
//!
//! Run with: `cargo run --example ch11_ex5_exclusive_condition`

use mini_bevy::{IntoScheduleConfigs, ResMut, Schedule, World};

struct Score(u32);

// ANCHOR: solution
/// A condition is any system that returns `bool`, exclusive ones included.
fn below_cap(world: &mut World) -> bool {
    world.resource::<Score>().0 < 3
}

fn add_point(mut score: ResMut<Score>) {
    score.0 += 1;
}
// ANCHOR_END: solution

fn main() {
    let mut world = World::new();
    world.insert_resource(Score(0));
    let mut schedule = Schedule::new();
    schedule.add_systems(add_point.run_if(below_cap));
    for run in 1..=5 {
        schedule.run(&mut world);
        println!("after run {run}: score = {}", world.resource::<Score>().0);
    }
}
