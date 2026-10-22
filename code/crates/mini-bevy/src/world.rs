//! The world: resources (one value per type) and entities with components.
//!
//! Every resource and every component column lives in its own `RefCell`, so
//! that a system can hold a shared borrow of one and an exclusive borrow of
//! another at the same time. Bevy uses `unsafe` code and the access sets of
//! the systems to the same end; here a conflict that the access sets missed
//! would panic instead of being undefined behavior.

use std::any::{Any, TypeId, type_name};
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;

// ANCHOR: component
/// A type that can be stored on an entity. Implement it for your types:
/// `impl Component for Position {}` (Bevy derives it).
pub trait Component: 'static {}
// ANCHOR_END: component

/// An entity: an index into the component columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Entity(pub u32);

impl Entity {
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

// ANCHOR: world
#[derive(Default)]
pub struct World {
    resources: HashMap<TypeId, RefCell<Box<dyn Any>>>,
    /// One column per component type: a `Vec<Option<T>>` indexed by entity.
    columns: HashMap<TypeId, RefCell<Box<dyn Any>>>,
    entities: u32,
}
// ANCHOR_END: world

impl World {
    pub fn new() -> World {
        World::default()
    }

    // -- resources ------------------------------------------------------------------

    pub fn insert_resource<T: 'static>(&mut self, value: T) {
        self.resources
            .insert(TypeId::of::<T>(), RefCell::new(Box::new(value)));
    }

    pub fn contains_resource<T: 'static>(&self) -> bool {
        self.resources.contains_key(&TypeId::of::<T>())
    }

    /// Borrow a resource. Panics if it is missing or mutably borrowed.
    pub fn resource<T: 'static>(&self) -> Ref<'_, T> {
        let cell = self.resource_cell::<T>();
        Ref::map(cell.borrow(), |b| b.downcast_ref::<T>().unwrap())
    }

    /// Borrow a resource mutably. Panics if it is missing or borrowed.
    pub fn resource_mut<T: 'static>(&self) -> RefMut<'_, T> {
        let cell = self.resource_cell::<T>();
        RefMut::map(cell.borrow_mut(), |b| b.downcast_mut::<T>().unwrap())
    }

    fn resource_cell<T: 'static>(&self) -> &RefCell<Box<dyn Any>> {
        self.resources
            .get(&TypeId::of::<T>())
            .unwrap_or_else(|| panic!("missing resource {}", type_name::<T>()))
    }

    // -- entities -------------------------------------------------------------------

    /// Create an entity with the components of `bundle`: one component, or a
    /// tuple of bundles.
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
        let entity = Entity(self.entities);
        self.entities += 1;
        bundle.insert(self, entity);
        entity
    }

    /// All entities, in the order they were spawned.
    pub fn entities(&self) -> impl Iterator<Item = Entity> + use<> {
        (0..self.entities).map(Entity)
    }

    pub fn entity_count(&self) -> usize {
        self.entities as usize
    }

    /// Add (or replace) one component of an entity.
    pub fn insert<C: Component>(&mut self, entity: Entity, component: C) {
        let column = self
            .columns
            .entry(TypeId::of::<C>())
            .or_insert_with(|| RefCell::new(Box::new(Vec::<Option<C>>::new())));
        let column = column.get_mut().downcast_mut::<Vec<Option<C>>>().unwrap();
        if column.len() <= entity.index() {
            column.resize_with(entity.index() + 1, || None);
        }
        column[entity.index()] = Some(component);
    }

    /// Borrow one component of an entity.
    pub fn get<C: Component>(&self, entity: Entity) -> Option<Ref<'_, C>> {
        let column = self.column::<C>()?;
        Ref::filter_map(column, |c| c.get(entity.index()).and_then(Option::as_ref)).ok()
    }

    /// Borrow the column of a component type, if any entity ever had one.
    pub fn column<C: Component>(&self) -> Option<Ref<'_, Vec<Option<C>>>> {
        let cell = self.columns.get(&TypeId::of::<C>())?;
        Some(Ref::map(cell.borrow(), |b| {
            b.downcast_ref::<Vec<Option<C>>>().unwrap()
        }))
    }

    /// Borrow the column of a component type mutably.
    pub fn column_mut<C: Component>(&self) -> Option<RefMut<'_, Vec<Option<C>>>> {
        let cell = self.columns.get(&TypeId::of::<C>())?;
        Some(RefMut::map(cell.borrow_mut(), |b| {
            b.downcast_mut::<Vec<Option<C>>>().unwrap()
        }))
    }
}

// ANCHOR: bundle
/// What `spawn` accepts: a component, or a tuple of bundles.
pub trait Bundle: 'static {
    fn insert(self, world: &mut World, entity: Entity);
}

/// One component is a bundle.
impl<C: Component> Bundle for C {
    fn insert(self, world: &mut World, entity: Entity) {
        world.insert(entity, self);
    }
}

/// A tuple of bundles is a bundle. This impl does not overlap the one above:
/// no tuple implements `Component`, and since `Component` belongs to this
/// crate and tuples belong to none, no other crate can make one implement it.
macro_rules! impl_bundle_tuple {
    ($($B:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<$($B: Bundle),*> Bundle for ($($B,)*) {
            fn insert(self, world: &mut World, entity: Entity) {
                let ($($B,)*) = self;
                $( $B.insert(world, entity); )*
            }
        }
    };
}
overload_macros::all_tuples!(impl_bundle_tuple, 0, 12, B);
// ANCHOR_END: bundle
