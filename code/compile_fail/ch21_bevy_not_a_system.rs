// harness: compile-fail E0277 workspace=ecosystem extern=bevy_ecs
//! `u32` is not a system parameter.
use bevy_ecs::prelude::*;

// ANCHOR: bad
fn award(points: u32) {
    println!("{points}");
}

pub fn build(schedule: &mut Schedule) {
    schedule.add_systems(award);
}
// ANCHOR_END: bad
