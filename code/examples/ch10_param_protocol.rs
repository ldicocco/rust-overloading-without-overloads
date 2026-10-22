// harness: run
//! The two phases of `SystemParam`, driven by hand: `init_state` and
//! `init_access` once, then `get_param` at every run.
//!
//! Run with: `cargo run --example ch10_param_protocol`

use mini_bevy::{Access, Local, Res, SystemParam, SystemParamItem, World};
use std::any::type_name;

struct Time(f32);

// ANCHOR: params
/// The parameters of an imaginary system `fn tick(time: Res<Time>, count:
/// Local<u32>)`, as one tuple type. A type needs its lifetimes spelled out to
/// be named here; `'static` will do, since only `Item` is ever handed out.
type Params = (Res<'static, Time>, Local<'static, u32>);
// ANCHOR_END: params

fn main() {
    let mut world = World::new();
    world.insert_resource(Time(0.5));

    // ANCHOR: phase_one
    // Phase 1, once, when the schedule is initialized.
    let mut state = <Params as SystemParam>::init_state(&mut world);
    let mut access = Access::new("tick");
    <Params as SystemParam>::init_access(&state, &mut access, &world);
    // ANCHOR_END: phase_one

    // ANCHOR: compare
    // What the access set says, before anything has run.
    let mut reader = Access::new("reader");
    reader.add_resource_read::<Time>();
    let mut writer = Access::new("writer");
    writer.add_resource_write::<Time>();
    println!(
        "may run alongside a reader of Time: {}",
        access.is_compatible(&reader)
    );
    println!(
        "may run alongside a writer of Time: {}",
        access.is_compatible(&writer)
    );
    // ANCHOR_END: compare

    // ANCHOR: phase_two
    // Phase 2, at every run.
    for run in 1..=3 {
        let (time, mut count) = <Params as SystemParam>::get_param(&mut state, &world);
        *count += 1;
        println!("run {run}: time = {}, count = {}", time.0, *count);
    }
    // ANCHOR_END: phase_two

    // ANCHOR: types
    println!("{}", type_name::<Params>());
    println!("{}", type_name::<SystemParamItem<'_, '_, Params>>());
    // ANCHOR_END: types

    // The state is just a value: here, `((), 3)`.
    let ((), count) = state;
    assert_eq!(count, 3);
}
