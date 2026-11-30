// harness: run
//! `add_systems` accepts a system, a tuple of anything it accepts (nested), and
//! the result of `run_if`. A run condition is itself a system: one that
//! returns `bool`.
//!
//! Run with: `cargo run --example ch11_configs_and_conditions`

use mini_bevy::{IntoScheduleConfigs, Res, ResMut, Schedule, World};

struct Paused(bool);
struct Frame(u32);
#[derive(Default)]
struct Log(Vec<String>);

// ANCHOR: systems
fn next_frame(mut frame: ResMut<Frame>) {
    frame.0 += 1;
}
fn physics(frame: Res<Frame>, mut log: ResMut<Log>) {
    log.0.push(format!("frame {}: physics", frame.0));
}
fn animation(frame: Res<Frame>, mut log: ResMut<Log>) {
    log.0.push(format!("frame {}: animation", frame.0));
}
fn autosave(frame: Res<Frame>, mut log: ResMut<Log>) {
    log.0.push(format!("frame {}: autosave", frame.0));
}
// ANCHOR_END: systems

// ANCHOR: conditions
/// A condition with a parameter.
fn not_paused(paused: Res<Paused>) -> bool {
    !paused.0
}

/// Another condition: a system with a different signature.
fn every_third_frame(frame: Res<Frame>) -> bool {
    frame.0.is_multiple_of(3)
}
// ANCHOR_END: conditions

fn main() {
    let mut world = World::new();
    world.insert_resource(Paused(false));
    world.insert_resource(Frame(0));
    world.insert_resource(Log::default());

    // ANCHOR: add
    let mut schedule = Schedule::new();
    schedule.add_systems((
        next_frame,
        (physics, animation).run_if(not_paused),
        autosave.run_if(every_third_frame),
    ));
    // ANCHOR_END: add

    // ANCHOR: run
    for frame in 1..=4 {
        world.resource_mut::<Paused>().0 = frame == 2;
        schedule.run(&mut world);
    }
    // ANCHOR_END: run
    for line in &world.resource::<Log>().0 {
        println!("{line}");
    }
}
