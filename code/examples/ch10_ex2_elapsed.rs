// harness: run
//! Exercise 10.2: a system parameter that reports the time since the system
//! last ran. Its state remembers the last time; its access is a read of `Clock`.
//!
//! Run with: `cargo run --example ch10_ex2_elapsed`

use mini_bevy::{Access, Local, Res, ResMut, Schedule, SystemParam, World};

/// The current time, in seconds.
struct Clock(f32);

// ANCHOR: solution
struct Elapsed<'w, 's> {
    clock: Res<'w, Clock>,
    last: &'s mut Option<f32>,
}

impl Elapsed<'_, '_> {
    /// Seconds since the previous call (0 the first time).
    fn get(&mut self) -> f32 {
        let now = self.clock.0;
        let elapsed = now - self.last.unwrap_or(now);
        *self.last = Some(now);
        elapsed
    }
}

impl SystemParam for Elapsed<'_, '_> {
    type State = Option<f32>;
    type Item<'w, 's> = Elapsed<'w, 's>;

    fn init_state(_: &mut World) -> Option<f32> {
        None
    }

    fn init_access(_: &Option<f32>, access: &mut Access, world: &World) {
        <Res<Clock> as SystemParam>::init_access(&(), access, world);
    }

    fn get_param<'w, 's>(
        last: &'s mut Option<f32>,
        world: &'w World,
    ) -> Elapsed<'w, 's> {
        let clock = <Res<Clock> as SystemParam>::get_param(&mut (), world);
        Elapsed { clock, last }
    }
}
// ANCHOR_END: solution

fn advance(mut clock: ResMut<Clock>) {
    clock.0 += 0.25;
}

fn every_frame(mut elapsed: Elapsed) {
    println!("every_frame: {:.2}s since last run", elapsed.get());
}

fn every_other_frame(mut elapsed: Elapsed, mut skip: Local<bool>) {
    *skip = !*skip;
    if !*skip {
        println!("every_other_frame: {:.2}s since last run", elapsed.get());
    }
}

fn main() {
    let mut world = World::new();
    world.insert_resource(Clock(0.0));
    let mut schedule = Schedule::new();
    schedule.add_systems((advance, every_frame, every_other_frame));
    for _ in 0..4 {
        schedule.run(&mut world);
    }
}
