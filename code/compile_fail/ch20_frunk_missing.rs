// harness: compile-fail E0277 workspace=ecosystem extern=frunk
//! The list has no `Clock`.
use frunk::hlist;

pub struct Config;
pub struct Pool;
pub struct Clock;

// ANCHOR: pluck
pub fn caller() -> Clock {
    let deps = hlist![Config, Pool];
    let (clock, _): (Clock, _) = deps.pluck();
    clock
}
// ANCHOR_END: pluck
