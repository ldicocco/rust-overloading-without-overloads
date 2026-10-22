// harness: compile-fail E0277 extern=mini_bevy
//! A type that does not implement `Component` cannot be spawned.
use mini_bevy::{Component, Entity, World};

pub struct Position(pub i32);
impl Component for Position {}

pub struct Score(pub u32); // no `impl Component for Score`

// ANCHOR: caller
pub fn caller(world: &mut World) -> Entity {
    world.spawn((Position(0), Score(10)))
}
// ANCHOR_END: caller
