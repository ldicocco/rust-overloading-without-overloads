// harness: run
//! The three blanket impls of `IntoSystem`, and which one each value uses.
//!
//! Run with: `cargo run --example ch11_into_system_tags`

use mini_bevy::{IntoSystem, ResMut, System, World, short_type_name};

struct Counter(u32);

fn bump(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

fn reset(world: &mut World) {
    world.resource_mut::<Counter>().0 = 0;
}

fn tag_of<In, Out, M, S: IntoSystem<In, Out, M>>(_: &S) -> String {
    short_type_name::<M>()
}

fn type_of<T>(_: &T) -> String {
    short_type_name::<T>()
}

fn main() {
    let mut world = World::new();
    world.insert_resource(Counter(0));

    // ANCHOR: tags
    println!("bump:  {}", tag_of(&bump));
    println!("reset: {}", tag_of(&reset));

    // A value that is already a system goes through the identity impl.
    let mut built = IntoSystem::into_system(bump);
    println!("built: {}", tag_of(&built));
    println!("built has type {}", type_of(&built));
    // ANCHOR_END: tags

    built.initialize(&mut world);
    built.run((), &mut world);
    world.run_system_once(built);
    world.run_system_once(reset);
    world.run_system_once(bump);
    println!("counter = {}", world.resource::<Counter>().0);
}
