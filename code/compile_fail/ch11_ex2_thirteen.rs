// harness: compile-fail E0277 extern=mini_bevy
//! Exercise 11.2: mini-bevy implements `SystemParamFunction` for up to twelve
//! parameters; a system with thirteen is not a system.
use mini_bevy::{Local, World};

// ANCHOR: system
#[allow(clippy::too_many_arguments)]
fn thirteen(
    _: Local<u8>,
    _: Local<u16>,
    _: Local<u32>,
    _: Local<u64>,
    _: Local<i8>,
    _: Local<i16>,
    _: Local<i32>,
    _: Local<i64>,
    _: Local<bool>,
    _: Local<char>,
    _: Local<String>,
    _: Local<f32>,
    _: Local<f64>,
) {
}

pub fn caller(world: &mut World) {
    world.run_system_once(thirteen);
}
// ANCHOR_END: system
