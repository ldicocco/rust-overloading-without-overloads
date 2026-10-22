// harness: run
//! The tags the compiler infers for mini-axum handlers and mini-bevy systems,
//! read as the proofs it found.
//!
//! Run with: `cargo run --example ch16_proof_tags`

use mini_axum::{FromRequestParts, Handler, Method, Parts, Path, State, StatusCode};
use mini_bevy::{IntoSystem, Res, ResMut, World, short_type_name};

// ANCHOR: helpers
/// The tag `T` of `H: Handler<T, S>`, for a router whose state is `S`.
fn tag_of<T, S, H: Handler<T, S>>(_: &H) -> String {
    short_type_name::<T>()
}

/// The marker `M` of `Sys: IntoSystem<(), (), M>`.
fn marker_of<M, Sys: IntoSystem<(), (), M>>(_: &Sys) -> String {
    short_type_name::<M>()
}
// ANCHOR_END: helpers

// ANCHOR: open
/// An extractor written in this crate, for a trait of another crate: allowed,
/// because the type is ours.
pub struct ApiKey(pub String);

impl<S: Send + Sync> FromRequestParts<S> for ApiKey {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        match parts.header("x-api-key") {
            Some(key) => Ok(ApiKey(key.to_string())),
            None => Err((StatusCode::UNAUTHORIZED, "missing key")),
        }
    }
}
// ANCHOR_END: open

#[derive(Clone)]
struct AppState;

async fn hello() -> &'static str {
    "hello"
}
async fn note(Path(id): Path<u32>) -> String {
    id.to_string()
}
async fn echo(Method(m): Method, body: String) -> String {
    format!("{m} {body}")
}
async fn admin(State(_): State<AppState>, ApiKey(key): ApiKey) -> String {
    key
}

struct Time(f32);
struct Score(u32);

fn tick(mut time: ResMut<Time>) {
    time.0 += 1.0;
}
fn award(mut score: ResMut<Score>, time: Res<Time>) {
    score.0 += time.0 as u32;
}
fn setup(world: &mut World) {
    world.insert_resource(Time(0.0));
}

fn main() {
    // ANCHOR: axum
    println!("hello -> {}", tag_of::<_, (), _>(&hello));
    println!("note  -> {}", tag_of::<_, (), _>(&note));
    println!("echo  -> {}", tag_of::<_, (), _>(&echo));
    println!("admin -> {}", tag_of::<_, AppState, _>(&admin));
    println!("value -> {}", tag_of::<_, (), _>(&"pong"));
    // ANCHOR_END: axum

    // ANCHOR: bevy
    println!("tick  -> {}", marker_of(&tick));
    println!("award -> {}", marker_of(&award));
    println!("setup -> {}", marker_of(&setup));
    // ANCHOR_END: bevy
}
