// harness: run
//! Systems with an input: the first argument `In<T>` is not a system
//! parameter but a value passed by whoever runs the system, for example the
//! system before it in a pipe.
//!
//! Run with: `cargo run --example ch11_input_and_pipe`

use mini_bevy::{In, IntoSystem, Res, ResMut, Schedule, World};

struct Settings {
    raw: &'static str,
}
#[derive(Default)]
struct Log(Vec<String>);

// ANCHOR: systems
/// No input; returns a value.
fn parse(settings: Res<Settings>) -> Result<u32, String> {
    settings
        .raw
        .parse()
        .map_err(|_| format!("not a number: {:?}", settings.raw))
}

/// Takes the output of `parse` as its input.
fn check(In(result): In<Result<u32, String>>, mut log: ResMut<Log>) -> u32 {
    match result {
        Ok(n) => n,
        Err(message) => {
            log.0.push(message);
            0
        }
    }
}

fn record(In(n): In<u32>, mut log: ResMut<Log>) {
    log.0.push(format!("value = {n}"));
}
// ANCHOR_END: systems

fn main() {
    let mut world = World::new();
    world.insert_resource(Settings { raw: "42" });
    world.insert_resource(Log::default());

    // ANCHOR: pipe
    let mut schedule = Schedule::new();
    schedule.add_systems(parse.pipe(check).pipe(record));
    println!("system: {}", schedule.system_names()[0]);
    schedule.run(&mut world);
    world.resource_mut::<Settings>().raw = "forty-two";
    schedule.run(&mut world);
    // ANCHOR_END: pipe

    // ANCHOR: once
    let doubled = world.run_system_once(
        parse.pipe(|In(r): In<Result<u32, String>>| r.map_or(-1, |n| 2 * i64::from(n))),
    );
    println!("run once: {doubled}");
    // ANCHOR_END: once

    for line in &world.resource::<Log>().0 {
        println!("log: {line}");
    }
}
