// harness: run
//! The tags the compiler infers for real axum 0.8.9 handlers and real
//! bevy_ecs 0.20.1 systems.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_real_tags`

use axum::extract::{Path, State};
use axum::handler::Handler;
use axum::http::Method;
use bevy_ecs::prelude::*;
use mini_bevy::short_type_name;

// ANCHOR: helpers
/// The tag `T` of axum's `H: Handler<T, S>`.
fn tag_of<T, S, H: Handler<T, S>>(_: &H) -> String {
    short_type_name::<T>()
}

/// The marker `M` of Bevy's `Sys: IntoSystem<(), Out, M>`.
fn marker_of<Out, M, Sys: IntoSystem<(), Out, M>>(_: &Sys) -> String {
    short_type_name::<M>()
}
// ANCHOR_END: helpers

#[derive(Clone)]
struct AppState;

async fn hello() -> &'static str {
    "hello"
}
async fn note(Path(id): Path<u32>) -> String {
    id.to_string()
}
async fn echo(method: Method, body: String) -> String {
    format!("{method} {body}")
}
async fn admin(State(_): State<AppState>, method: Method) -> String {
    method.to_string()
}

#[derive(Resource)]
struct Time(f32);
#[derive(Resource)]
struct Score(u32);

fn tick(mut time: ResMut<Time>) {
    time.0 += 1.0;
}
fn award(mut score: ResMut<Score>, time: Res<Time>) {
    score.0 += time.0 as u32;
}
fn setup(world: &mut World) {
    world.insert_resource(Score(0));
}

fn main() {
    // ANCHOR: axum
    println!("hello -> {}", tag_of::<_, (), _>(&hello));
    println!("note  -> {}", tag_of::<_, (), _>(&note));
    println!("echo  -> {}", tag_of::<_, (), _>(&echo));
    println!("admin -> {}", tag_of::<_, AppState, _>(&admin));
    // ANCHOR_END: axum

    // ANCHOR: bevy
    println!("tick  -> {}", marker_of(&tick));
    println!("award -> {}", marker_of(&award));
    println!("setup -> {}", marker_of(&setup));
    // ANCHOR_END: bevy
}
