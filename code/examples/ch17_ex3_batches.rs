// harness: run
//! Exercise 17.3: the batches of five systems, predicted by hand and computed
//! by the scheduler.
//!
//! Run with: `cargo run --example ch17_ex3_batches`

use mini_bevy::{Res, ResMut, Schedule, World};

struct A;
struct B;
struct C;

// ANCHOR: solution
fn a(_: ResMut<A>) {}
fn b(_: Res<A>, _: ResMut<B>) {}
fn c(_: Res<B>) {}
fn d(_: Res<A>) {}
fn e(_: ResMut<C>) {}
// ANCHOR_END: solution

fn main() {
    let mut world = World::new();
    world.insert_resource(A);
    world.insert_resource(B);
    world.insert_resource(C);
    let mut schedule = Schedule::new();
    schedule.add_systems((a, b, c, d, e));
    schedule.initialize(&mut world);
    for (i, batch) in schedule.batches().iter().enumerate() {
        println!("{i}: {}", batch.join(" | "));
    }
}
