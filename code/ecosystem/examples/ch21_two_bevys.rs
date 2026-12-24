// harness: run
//! The same systems and the same order of runs, once with mini-bevy and once
//! with bevy_ecs 0.20.1.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_two_bevys`

// ANCHOR: systems
/// Components, resources and systems. The arguments are the attributes that
/// Bevy needs on the data types; mini-bevy needs none.
macro_rules! simulation {
    ($(#[$component:meta])* ; $(#[$resource:meta])*) => {
        $(#[$component])*
        struct Position(f32);
        $(#[$component])*
        struct Velocity(f32);
        $(#[$resource])*
        struct Time(f32);
        $(#[$resource])*
        struct Log(Vec<String>);

        fn tick(mut time: ResMut<Time>) {
            time.0 += 0.5;
        }

        // Bevy hands out `Mut<Position>`, a smart pointer that needs `mut` to
        // be written through; mini-bevy hands out a plain `&mut Position`.
        #[allow(unused_mut)]
        fn movement(time: Res<Time>, mut bodies: Query<(&mut Position, &Velocity)>) {
            for (mut position, velocity) in &mut bodies {
                position.0 += velocity.0 * time.0;
            }
        }

        fn report(
            mut bodies: Query<&Position>,
            mut log: ResMut<Log>,
            mut runs: Local<u32>,
        ) {
            *runs += 1;
            let mut total = 0.0;
            for position in &mut bodies {
                total += position.0;
            }
            log.0.push(format!("run {}: total {total}", *runs));
        }
    };
}
// ANCHOR_END: systems

// ANCHOR: mini
mod mini {
    use mini_bevy::{App, Component, IntoScheduleConfigs, Local, Query, Res, ResMut};
    simulation!(;);
    impl Component for Position {}
    impl Component for Velocity {}

    pub fn run() -> Vec<String> {
        let mut app = App::new();
        app.insert_resource(Time(0.0))
            .insert_resource(Log(Vec::new()));
        app.world.spawn((Position(0.0), Velocity(1.0)));
        app.world.spawn((Position(1.0), Velocity(4.0)));
        app.add_systems((tick, movement, report).into_configs());
        app.update().update();
        app.world.resource::<Log>().0.clone()
    }
}
// ANCHOR_END: mini

// ANCHOR: real
mod real {
    use bevy_ecs::prelude::*;
    simulation!(#[derive(Component)]; #[derive(Resource)]);

    pub fn run() -> Vec<String> {
        let mut world = World::new();
        world.insert_resource(Time(0.0));
        world.insert_resource(Log(Vec::new()));
        world.spawn((Position(0.0), Velocity(1.0)));
        world.spawn((Position(1.0), Velocity(4.0)));
        let mut schedule = Schedule::default();
        schedule.add_systems((tick, movement, report).chain());
        schedule.run(&mut world);
        schedule.run(&mut world);
        world.resource::<Log>().0.clone()
    }
}
// ANCHOR_END: real

fn main() {
    // ANCHOR: compare
    let (from_mini, from_real) = (mini::run(), real::run());
    println!("mini-bevy: {from_mini:?}");
    println!("bevy_ecs:  {from_real:?}");
    println!("same: {}", from_mini == from_real);
    // ANCHOR_END: compare
}
