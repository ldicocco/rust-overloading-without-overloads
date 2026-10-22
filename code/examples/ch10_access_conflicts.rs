// harness: run
//! Access sets are checked when a system is initialized, before it runs: a
//! system whose parameters would alias a mutable borrow is refused with a panic.
//!
//! Run with: `cargo run --example ch10_access_conflicts`

use mini_bevy::{Component, IntoSystem, Query, Res, ResMut, World};
use std::panic::{self, AssertUnwindSafe};

struct Score(u32);
struct Position;
impl Component for Position {}

// ANCHOR: systems
fn two_readers(
    a: Res<Score>,
    b: Res<Score>,
    _p: Query<&Position>,
    _q: Query<&Position>,
) {
    assert_eq!(a.0, b.0);
}

fn reader_and_writer(_read: Res<Score>, _write: ResMut<Score>) {}

fn aliasing_query(_query: Query<(&Position, &mut Position)>) {}

fn two_queries(_read: Query<&Position>, _write: Query<&mut Position>) {}
// ANCHOR_END: systems

// ANCHOR: try_run
/// Initialize and run a system; report the panic message if it panics.
fn try_run<M>(world: &mut World, name: &str, system: impl IntoSystem<(), (), M>) {
    match panic::catch_unwind(AssertUnwindSafe(|| world.run_system_once(system))) {
        Ok(()) => println!("{name}: ran"),
        Err(payload) => {
            let message = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            println!("{name}: panicked: {message}");
        }
    }
}
// ANCHOR_END: try_run

fn main() {
    // Keep the panics out of the output: `try_run` prints them itself.
    panic::set_hook(Box::new(|_| {}));

    let mut world = World::new();
    world.insert_resource(Score(7));
    world.spawn(Position);

    // ANCHOR: runs
    try_run(&mut world, "two_readers", two_readers);
    try_run(&mut world, "reader_and_writer", reader_and_writer);
    try_run(&mut world, "aliasing_query", aliasing_query);
    try_run(&mut world, "two_queries", two_queries);
    // ANCHOR_END: runs
}
