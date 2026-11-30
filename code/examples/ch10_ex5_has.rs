// harness: run
//! Exercise 10.5: `Has<T>`, a query item that says whether the entity has a
//! component, without handing out the component itself.
//!
//! Run with: `cargo run --example ch10_ex5_has`

use mini_bevy::query::FetchIter;
use mini_bevy::{Access, Component, Query, QueryData, World};
use std::cell::Ref;
use std::iter;
use std::marker::PhantomData;

struct Name(&'static str);
struct Frozen;
impl Component for Name {}
impl Component for Frozen {}

// ANCHOR: solution
struct Has<T>(PhantomData<T>);

impl<T: Component> QueryData for Has<T> {
    // The column is borrowed to look at which slots are filled.
    type Fetch<'w> = Option<Ref<'w, Vec<Option<T>>>>;
    type Item<'f>
        = bool
    where
        Self: 'f;

    fn init_access(access: &mut Access) {
        // A shared borrow of the column: register it as a read.
        access.add_component_read::<T>();
    }

    fn fetch(world: &World) -> Self::Fetch<'_> {
        world.column::<T>()
    }

    fn iter<'f>(fetch: &'f mut Self::Fetch<'_>, n: usize) -> FetchIter<'f, bool>
    where
        Self: 'f,
    {
        // Every entity matches; the item is whether its slot is filled.
        let filled: Box<dyn Iterator<Item = bool> + 'f> = match fetch {
            Some(column) => Box::new(column.iter().map(Option::is_some)),
            None => Box::new(iter::empty()),
        };
        Box::new(filled.chain(iter::repeat(false)).take(n).map(Some))
    }
}
// ANCHOR_END: solution

// ANCHOR: system
fn report(mut query: Query<(&Name, Has<Frozen>)>) {
    for (name, frozen) in &mut query {
        println!("{}: frozen = {frozen}", name.0);
    }
}
// ANCHOR_END: system

fn main() {
    let mut world = World::new();
    world.spawn((Name("lake"), Frozen));
    world.spawn(Name("river"));
    world.spawn((Frozen, Name("pond")));
    world.run_system_once(report);
}
