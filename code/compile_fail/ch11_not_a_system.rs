// harness: compile-fail E0277 extern=mini_bevy
//! A function with an argument that is not a system parameter is not a system.
use mini_bevy::{Res, Schedule};

pub struct Time(pub f32);

// ANCHOR: caller
fn wait(time: Res<Time>, seconds: f32) {
    let _ = (time.0, seconds);
}

pub fn caller(schedule: &mut Schedule) {
    schedule.add_systems(wait);
}
// ANCHOR_END: caller
