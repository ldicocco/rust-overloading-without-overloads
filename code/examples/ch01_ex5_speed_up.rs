// harness: run
//! Exercise 1.5: one more system, with yet another signature.
//!
//! Run with: `cargo run --example ch01_ex5_speed_up`

use mini_bevy::{App, Component, Entity, Query, Res, ResMut};

struct Position(f32);
struct Velocity(f32);
impl Component for Position {}
impl Component for Velocity {}

struct Time {
    step: f32,
    frame: u32,
}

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

// ANCHOR: solution
/// Doubles every velocity: one parameter, a query with mutable access.
fn speed_up(mut velocities: Query<&mut Velocity>) {
    for velocity in &mut velocities {
        velocity.0 *= 2.0;
    }
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Time {
        step: 0.5,
        frame: 0,
    });
    app.world.spawn((Position(0.0), Velocity(2.0)));
    app.world.spawn(Position(10.0));
    app.add_systems((tick, speed_up, movement, report));
    app.update().update();
}
// ANCHOR_END: solution
