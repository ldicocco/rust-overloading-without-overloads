//! System parameters: the types a system may take as arguments.

use crate::access::{Access, short_type_name};
use crate::world::World;
use std::cell::{Ref, RefMut};
use std::ops::{Deref, DerefMut};

// ANCHOR: system_param
/// A value a system can ask for. The protocol has two phases, as in Bevy:
///
/// - when the schedule is initialized, `init_state` creates the parameter's
///   persistent state and `init_access` records what it reads and writes;
/// - every time the system runs, `get_param` produces the value itself.
pub trait SystemParam: Sized {
    /// Data kept between runs of the system (`()` for most parameters).
    type State: 'static;

    /// The value handed to the system: the same type as `Self`, with the
    /// lifetimes of this particular run. `'w` is the borrow of the world and
    /// `'s` the borrow of the state.
    type Item<'w, 's>: SystemParam<State = Self::State>;

    fn init_state(world: &mut World) -> Self::State;

    fn init_access(state: &Self::State, access: &mut Access, world: &World);

    fn get_param<'w, 's>(
        state: &'s mut Self::State,
        world: &'w World,
    ) -> Self::Item<'w, 's>;
}

/// The value of parameter `P` during one run.
pub type SystemParamItem<'w, 's, P> = <P as SystemParam>::Item<'w, 's>;
// ANCHOR_END: system_param

// ANCHOR: res
/// Shared access to the resource `T`.
pub struct Res<'w, T: 'static>(Ref<'w, T>);

impl<T: 'static> Deref for Res<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: 'static> SystemParam for Res<'_, T> {
    type State = ();
    type Item<'w, 's> = Res<'w, T>;

    fn init_state(_: &mut World) {}

    fn init_access(_: &(), access: &mut Access, world: &World) {
        let name = short_type_name::<T>();
        assert!(
            world.contains_resource::<T>(),
            "resource {name} does not exist"
        );
        access.add_resource_read::<T>();
    }

    fn get_param<'w, 's>(_: &'s mut (), world: &'w World) -> Res<'w, T> {
        Res(world.resource::<T>())
    }
}
// ANCHOR_END: res

/// Exclusive access to the resource `T`.
pub struct ResMut<'w, T: 'static>(RefMut<'w, T>);

impl<T: 'static> Deref for ResMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: 'static> DerefMut for ResMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

impl<T: 'static> SystemParam for ResMut<'_, T> {
    type State = ();
    type Item<'w, 's> = ResMut<'w, T>;

    fn init_state(_: &mut World) {}

    fn init_access(_: &(), access: &mut Access, world: &World) {
        let name = short_type_name::<T>();
        assert!(
            world.contains_resource::<T>(),
            "resource {name} does not exist"
        );
        access.add_resource_write::<T>();
    }

    fn get_param<'w, 's>(_: &'s mut (), world: &'w World) -> ResMut<'w, T> {
        ResMut(world.resource_mut::<T>())
    }
}

// ANCHOR: local
/// A value private to one system that persists between its runs. It lives in
/// the parameter's state, which is why it borrows for `'s`, not `'w`.
pub struct Local<'s, T: Default + 'static>(&'s mut T);

impl<T: Default + 'static> Deref for Local<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0
    }
}

impl<T: Default + 'static> DerefMut for Local<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0
    }
}

impl<T: Default + 'static> SystemParam for Local<'_, T> {
    type State = T;
    type Item<'w, 's> = Local<'s, T>;

    fn init_state(_: &mut World) -> T {
        T::default()
    }

    fn init_access(_: &T, _: &mut Access, _: &World) {}

    fn get_param<'w, 's>(state: &'s mut T, _: &'w World) -> Local<'s, T> {
        Local(state)
    }
}
// ANCHOR_END: local

// ANCHOR: param_tuple
/// A tuple of parameters is a parameter: its state is the tuple of the states,
/// its accesses are the union of the accesses, and its item is the tuple of the
/// items.
macro_rules! impl_system_param_tuple {
    ($($P:ident),*) => {
        #[allow(non_snake_case, unused_variables, clippy::unused_unit)]
        impl<$($P: SystemParam),*> SystemParam for ($($P,)*) {
            type State = ($($P::State,)*);
            type Item<'w, 's> = ($($P::Item<'w, 's>,)*);

            fn init_state(world: &mut World) -> Self::State {
                ($($P::init_state(world),)*)
            }

            fn init_access(state: &Self::State, access: &mut Access, world: &World) {
                let ($($P,)*) = state;
                $( $P::init_access($P, access, world); )*
            }

            fn get_param<'w, 's>(
                state: &'s mut Self::State,
                world: &'w World,
            ) -> Self::Item<'w, 's> {
                let ($($P,)*) = state;
                ($($P::get_param($P, world),)*)
            }
        }
    };
}
overload_macros::all_tuples!(impl_system_param_tuple, 0, 12, P);
// ANCHOR_END: param_tuple
