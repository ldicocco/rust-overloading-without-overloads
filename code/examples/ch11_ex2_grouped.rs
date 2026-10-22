// harness: run
//! Exercise 11.2: a tuple of parameters is one parameter, so thirteen
//! parameters fit in a system of two arguments.
//!
//! Run with: `cargo run --example ch11_ex2_grouped`

use mini_bevy::{Local, World};

// ANCHOR: solution
#[allow(clippy::type_complexity)]
fn thirteen(
    small: (
        Local<u8>,
        Local<u16>,
        Local<u32>,
        Local<u64>,
        Local<i8>,
        Local<i16>,
    ),
    large: (
        Local<i32>,
        Local<i64>,
        Local<bool>,
        Local<char>,
        Local<String>,
        Local<f32>,
        Local<f64>,
    ),
) {
    let (mut a, ..) = small;
    let (.., mut g) = large;
    *a += 1;
    *g += 0.5;
    println!("a = {}, g = {}", *a, *g);
}
// ANCHOR_END: solution

fn main() {
    let mut world = World::new();
    world.run_system_once(thirteen);
}
