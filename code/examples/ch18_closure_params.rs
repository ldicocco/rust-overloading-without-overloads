// harness: run
//! Closures as handlers and systems: annotate every parameter with its full,
//! owned type. Lifetimes elided in those types are fine.
//!
//! Run with: `cargo run --example ch18_closure_params`

use mini_axum::{Path, Request, Router, get};
use mini_bevy::{Component, Query, Res, World};

struct Score(u32);

struct Position(i32);
impl Component for Position {}

fn main() {
    // ANCHOR: axum
    let app = Router::new().route(
        "/notes/{id}",
        get(|Path(id): Path<u32>| async move { format!("note {id}") }),
    );
    println!("{}", app.handle(Request::get("/notes/7")));
    // ANCHOR_END: axum

    // ANCHOR: bevy
    let mut world = World::new();
    world.insert_resource(Score(40));
    world.spawn(Position(1));
    world.spawn(Position(2));
    let score = world.run_system_once(|score: Res<Score>| score.0 + 2);
    let total = world.run_system_once(|mut q: Query<&Position>| {
        q.iter_mut().map(|p| p.0).sum::<i32>()
    });
    println!("score {score}, positions add up to {total}");
    // ANCHOR_END: bevy
}
