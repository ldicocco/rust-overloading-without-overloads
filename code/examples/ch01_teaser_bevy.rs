// harness: run
//! A preview of Chapters 10 and 11: one call, `add_systems`, accepts a tuple of
//! functions whose signatures have nothing in common.
//!
//! Run with: `cargo run --example ch01_teaser_bevy`

use mini_bevy::{App, Component, Entity, Local, Query, Res, ResMut};

struct Position(f32);
struct Velocity(f32);
impl Component for Position {}
impl Component for Velocity {}

struct Time {
    step: f32,
    frame: u32,
}

// ANCHOR: systems
fn tick(mut time: ResMut<Time>) {
    time.frame += 1;
}

fn movement(mut moving: Query<(&mut Position, &Velocity)>, time: Res<Time>) {
    for (position, velocity) in &mut moving {
        position.0 += velocity.0 * time.step;
    }
}

fn report(mut all: Query<(Entity, &Position)>, time: Res<Time>) {
    for (entity, position) in &mut all {
        println!(
            "frame {}: entity {} at {:.1}",
            time.frame, entity.0, position.0
        );
    }
}

fn count_runs(mut runs: Local<u32>) {
    *runs += 1;
    println!("count_runs has run {} time(s)", *runs);
}
// ANCHOR_END: systems

fn main() {
    // ANCHOR: app
    let mut app = App::new();
    app.insert_resource(Time {
        step: 0.5,
        frame: 0,
    });
    app.world.spawn((Position(0.0), Velocity(2.0)));
    app.world.spawn(Position(10.0));
    app.add_systems((tick, movement, report, count_runs));
    app.update().update();
    // ANCHOR_END: app
}
