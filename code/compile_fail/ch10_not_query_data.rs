// harness: compile-fail E0277 extern=mini_bevy
//! A query asks for references to components (or `Entity`, `Option`, tuples):
//! a bare component type is not query data.
use mini_bevy::{Component, Query};

pub struct Position(pub f32);
impl Component for Position {}

// ANCHOR: system
pub fn movement(_query: Query<Position>) {}
// ANCHOR_END: system
