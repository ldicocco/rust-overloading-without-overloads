// harness: run
//! The simulation that Chapters 10 and 11 take apart: three entities, two
//! resources and three systems with three different signatures.
//!
//! Run with: `cargo run --example ch10_simulation`

use mini_bevy::{App, Component, Entity, Query, Res, ResMut};

// ANCHOR: data
#[derive(Debug)]
struct Position(f32);
struct Velocity(f32);
struct Name(&'static str);
impl Component for Position {}
impl Component for Velocity {}
impl Component for Name {}

/// Seconds per frame.
struct Time(f32);
#[derive(Default)]
struct Log(Vec<String>);
// ANCHOR_END: data

// ANCHOR: systems
fn movement(mut query: Query<(&mut Position, &Velocity)>, time: Res<Time>) {
    for (position, velocity) in &mut query {
        position.0 += velocity.0 * time.0;
    }
}

fn report(mut query: Query<(Entity, &Name, &Position)>, mut log: ResMut<Log>) {
    for (entity, name, position) in &mut query {
        log.0
            .push(format!("{:?} {} at {:.1}", entity, name.0, position.0));
    }
}

fn speed_up(mut time: ResMut<Time>) {
    time.0 *= 2.0;
}
// ANCHOR_END: systems

fn main() {
    // ANCHOR: app
    let mut app = App::new();
    app.insert_resource(Time(0.5))
        .insert_resource(Log::default());
    app.world.spawn((Name("ant"), Position(0.0), Velocity(1.0)));
    app.world.spawn((Name("rock"), Position(5.0)));
    app.world.spawn((Name("bee"), Position(1.0), Velocity(4.0)));
    app.add_systems((movement, report, speed_up));
    app.update().update();
    // ANCHOR_END: app

    for line in &app.world.resource::<Log>().0 {
        println!("{line}");
    }
}
