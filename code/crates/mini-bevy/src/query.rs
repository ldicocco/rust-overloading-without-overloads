//! Queries: iterate over the entities that have some components.
//!
//! `Query<(&Position, &mut Velocity)>` is another case of overloading on a
//! tuple of types: `QueryData` is implemented for `&T`, `&mut T`, `Entity`,
//! `Option<D>` and tuples of query data, and each impl says what it reads or
//! writes.

use crate::access::Access;
use crate::param::SystemParam;
use crate::world::{Component, Entity, World};
use std::cell::{Ref, RefMut};
use std::iter;
use std::marker::PhantomData;

/// An iterator with one item per entity: `None` when the entity lacks the data.
pub type FetchIter<'f, Item> = Box<dyn Iterator<Item = Option<Item>> + 'f>;

// ANCHOR: query_data
/// What a query may ask for, per entity.
pub trait QueryData {
    /// The borrows held while the query is alive: the component columns.
    type Fetch<'w>;
    /// The value for one entity, borrowed from the fetch.
    type Item<'f>
    where
        Self: 'f;

    fn init_access(access: &mut Access);

    fn fetch(world: &World) -> Self::Fetch<'_>;

    /// One element per entity, in order: `Some(item)` if the entity matches.
    fn iter<'f>(
        fetch: &'f mut Self::Fetch<'_>,
        entities: usize,
    ) -> FetchIter<'f, Self::Item<'f>>
    where
        Self: 'f;
}
// ANCHOR_END: query_data

/// Pad a column to one element per entity.
fn padded<'f, I: 'f>(
    items: impl Iterator<Item = Option<I>> + 'f,
    n: usize,
) -> FetchIter<'f, I> {
    Box::new(items.chain(iter::repeat_with(|| None)).take(n))
}

// ANCHOR: query_impls
impl<T: Component> QueryData for &T {
    type Fetch<'w> = Option<Ref<'w, Vec<Option<T>>>>;
    type Item<'f>
        = &'f T
    where
        Self: 'f;

    fn init_access(access: &mut Access) {
        access.add_component_read::<T>();
    }

    fn fetch(world: &World) -> Self::Fetch<'_> {
        world.column::<T>()
    }

    fn iter<'f>(fetch: &'f mut Self::Fetch<'_>, n: usize) -> FetchIter<'f, &'f T>
    where
        Self: 'f,
    {
        match fetch {
            Some(column) => padded(column.iter().map(Option::as_ref), n),
            None => padded(iter::empty(), n),
        }
    }
}

impl<T: Component> QueryData for &mut T {
    type Fetch<'w> = Option<RefMut<'w, Vec<Option<T>>>>;
    type Item<'f>
        = &'f mut T
    where
        Self: 'f;

    fn init_access(access: &mut Access) {
        access.add_component_write::<T>();
    }

    fn fetch(world: &World) -> Self::Fetch<'_> {
        world.column_mut::<T>()
    }

    fn iter<'f>(fetch: &'f mut Self::Fetch<'_>, n: usize) -> FetchIter<'f, &'f mut T>
    where
        Self: 'f,
    {
        match fetch {
            Some(column) => padded(column.iter_mut().map(Option::as_mut), n),
            None => padded(iter::empty(), n),
        }
    }
}
// ANCHOR_END: query_impls

impl QueryData for Entity {
    type Fetch<'w> = ();
    type Item<'f> = Entity;

    fn init_access(_: &mut Access) {}

    fn fetch(_: &World) {}

    fn iter<'f>(_: &'f mut (), n: usize) -> FetchIter<'f, Entity>
    where
        Self: 'f,
    {
        Box::new((0..).map(|i| Some(Entity(i))).take(n))
    }
}

/// `Option<D>`: every entity matches; the item is `None` where `D` would not.
impl<D: QueryData> QueryData for Option<D> {
    type Fetch<'w> = D::Fetch<'w>;
    type Item<'f>
        = Option<D::Item<'f>>
    where
        Self: 'f;

    fn init_access(access: &mut Access) {
        D::init_access(access);
    }

    fn fetch(world: &World) -> Self::Fetch<'_> {
        D::fetch(world)
    }

    fn iter<'f>(
        fetch: &'f mut Self::Fetch<'_>,
        n: usize,
    ) -> FetchIter<'f, Self::Item<'f>>
    where
        Self: 'f,
    {
        Box::new(D::iter(fetch, n).map(Some))
    }
}

// ANCHOR: query_tuple
/// A tuple of query data matches the entities that match every element.
macro_rules! impl_query_data_tuple {
    ($($D:ident),*) => {
        #[allow(
            non_snake_case,
            unused_variables,
            unreachable_patterns,
            clippy::unused_unit
        )]
        impl<$($D: QueryData),*> QueryData for ($($D,)*) {
            type Fetch<'w> = ($($D::Fetch<'w>,)*);
            type Item<'f>
                = ($($D::Item<'f>,)*)
            where
                Self: 'f;

            fn init_access(access: &mut Access) {
                $( $D::init_access(access); )*
            }

            fn fetch(world: &World) -> Self::Fetch<'_> {
                ($($D::fetch(world),)*)
            }

            fn iter<'f>(
                fetch: &'f mut Self::Fetch<'_>,
                n: usize,
            ) -> FetchIter<'f, Self::Item<'f>>
            where
                Self: 'f,
            {
                let ($($D,)*) = fetch;
                let mut iters = ($($D::iter($D, n),)*);
                Box::new((0..n).map(move |_| {
                    let ($($D,)*) = &mut iters;
                    $( let $D = $D.next().flatten(); )*
                    match ($($D,)*) {
                        ($(Some($D),)*) => Some(($($D,)*)),
                        _ => None,
                    }
                }))
            }
        }
    };
}
overload_macros::all_tuples!(impl_query_data_tuple, 0, 8, D);
// ANCHOR_END: query_tuple

// ANCHOR: query
/// A system parameter that iterates over the entities matching `D`.
pub struct Query<'w, 's, D: QueryData> {
    fetch: D::Fetch<'w>,
    entities: usize,
    _state: PhantomData<&'s ()>,
}

impl<'w, 's, D: QueryData> Query<'w, 's, D> {
    /// The items of the matching entities.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = D::Item<'_>> {
        D::iter(&mut self.fetch, self.entities).flatten()
    }
}

/// The `'static` bound is here and not on `QueryData`, so that a signature can
/// say `Query<&Position>`: its elided lifetime is inferred to be `'static`
/// when the function is used as a system.
impl<D: QueryData + 'static> SystemParam for Query<'_, '_, D> {
    type State = ();
    type Item<'w, 's> = Query<'w, 's, D>;

    fn init_state(_: &mut World) {}

    fn init_access(_: &(), access: &mut Access, _: &World) {
        D::init_access(access);
    }

    fn get_param<'w, 's>(_: &'s mut (), world: &'w World) -> Query<'w, 's, D> {
        Query {
            fetch: D::fetch(world),
            entities: world.entity_count(),
            _state: PhantomData,
        }
    }
}
// ANCHOR_END: query

impl<'a, 'w, 's, D: QueryData> IntoIterator for &'a mut Query<'w, 's, D> {
    type Item = D::Item<'a>;
    type IntoIter = iter::Flatten<FetchIter<'a, D::Item<'a>>>;

    fn into_iter(self) -> Self::IntoIter {
        D::iter(&mut self.fetch, self.entities).flatten()
    }
}
