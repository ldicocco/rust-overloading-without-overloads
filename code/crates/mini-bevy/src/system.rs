//! Systems: functions whose arguments are all system parameters.

use crate::access::{Access, short_type_name};
use crate::param::{SystemParam, SystemParamItem};
use crate::world::World;
use std::marker::PhantomData;

// ANCHOR: system
/// A system with its type erased: what a schedule stores.
pub trait System: 'static {
    /// The value passed in by whoever runs the system (`()` for most).
    type In;
    /// The value the system returns (`()` for most).
    type Out;

    fn name(&self) -> &str;

    /// Create the parameters' state and record their accesses.
    fn initialize(&mut self, world: &mut World);

    fn access(&self) -> &Access;

    fn run(&mut self, input: Self::In, world: &mut World) -> Self::Out;
}

/// A boxed system.
pub type BoxedSystem<In = (), Out = ()> = Box<dyn System<In = In, Out = Out>>;
// ANCHOR_END: system

// ANCHOR: system_param_function
/// The input of a system that takes one: `fn double(In(x): In<i32>) -> i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct In<T>(pub T);

/// A function whose arguments are system parameters. `Marker` is a tag: the
/// function-pointer type `fn(P1, ..., Pn) -> Out` built from the parameters.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a valid system",
    label = "invalid system",
    note = "every argument of a system must be a system parameter (`Res`, `ResMut`, \
            `Local`, `Query`, ...), except an optional `In<T>` first argument"
)]
pub trait SystemParamFunction<Marker>: 'static {
    type In;
    type Out;
    type Param: SystemParam;

    fn run(
        &mut self,
        input: Self::In,
        param: SystemParamItem<'_, '_, Self::Param>,
    ) -> Self::Out;
}

/// Tag for systems whose first argument is `In<T>`.
#[derive(Debug, Clone, Copy)]
pub struct HasSystemInput;

macro_rules! impl_system_function {
    ($($P:ident),*) => {
        // ANCHOR: fn_marker_impl
        #[allow(non_snake_case)]
        impl<Out, Func, $($P: SystemParam),*> SystemParamFunction<fn($($P,)*) -> Out>
            for Func
        where
            Func: 'static,
            // The first bound lets the compiler infer every `Pi` from the
            // function's signature; the second says that the function accepts
            // what `run` will actually pass, for any lifetimes `'w` and `'s`.
            for<'a> &'a mut Func:
                FnMut($($P),*) -> Out +
                FnMut($(SystemParamItem<$P>),*) -> Out,
            Out: 'static,
        {
            type In = ();
            type Out = Out;
            type Param = ($($P,)*);

            fn run(
                &mut self,
                _input: (),
                param: SystemParamItem<'_, '_, ($($P,)*)>,
            ) -> Out {
                // Calling `self` directly does not compile: the compiler does not use
                // the bound on `&'a mut Func` to treat `self` as callable. A helper
                // taking `impl FnMut` checks that bound instead (Bevy does the same).
                #[allow(clippy::too_many_arguments)]
                fn call_inner<Out, $($P,)*>(
                    mut f: impl FnMut($($P,)*) -> Out,
                    $($P: $P,)*
                ) -> Out {
                    f($($P,)*)
                }
                let ($($P,)*) = param;
                call_inner(self, $($P),*)
            }
        }
        // ANCHOR_END: fn_marker_impl

        // ANCHOR: input_impl
        #[allow(non_snake_case)]
        impl<Input, Out, Func, $($P: SystemParam),*>
            SystemParamFunction<(HasSystemInput, fn(In<Input>, $($P,)*) -> Out)>
            for Func
        where
            Func: 'static,
            for<'a> &'a mut Func:
                FnMut(In<Input>, $($P),*) -> Out +
                FnMut(In<Input>, $(SystemParamItem<$P>),*) -> Out,
            Input: 'static,
            Out: 'static,
        {
            type In = Input;
            type Out = Out;
            type Param = ($($P,)*);

            fn run(
                &mut self,
                input: Input,
                param: SystemParamItem<'_, '_, ($($P,)*)>,
            ) -> Out {
                #[allow(clippy::too_many_arguments)]
                fn call_inner<Input, Out, $($P,)*>(
                    mut f: impl FnMut(In<Input>, $($P,)*) -> Out,
                    input: In<Input>,
                    $($P: $P,)*
                ) -> Out {
                    f(input, $($P,)*)
                }
                let ($($P,)*) = param;
                call_inner(self, In(input), $($P),*)
            }
        }
        // ANCHOR_END: input_impl
    };
}
overload_macros::all_tuples!(impl_system_function, 0, 12, P);
// ANCHOR_END: system_param_function

// ANCHOR: function_system
/// A function with the state and accesses of its parameters.
pub struct FunctionSystem<Marker, F: SystemParamFunction<Marker>> {
    func: F,
    name: String,
    state: Option<<F::Param as SystemParam>::State>,
    access: Access,
    // `fn() -> Marker`: the system owns no `Marker`, and the tag does not
    // affect whether the system is `Send`, `Sync` or covariant.
    _marker: PhantomData<fn() -> Marker>,
}

impl<Marker: 'static, F: SystemParamFunction<Marker>> System
    for FunctionSystem<Marker, F>
{
    type In = F::In;
    type Out = F::Out;

    fn name(&self) -> &str {
        &self.name
    }

    fn initialize(&mut self, world: &mut World) {
        let state = <F::Param as SystemParam>::init_state(world);
        self.access = Access::new(&self.name);
        <F::Param as SystemParam>::init_access(&state, &mut self.access, world);
        self.state = Some(state);
    }

    fn access(&self) -> &Access {
        &self.access
    }

    fn run(&mut self, input: F::In, world: &mut World) -> F::Out {
        let state = self.state.as_mut().expect("the system was not initialized");
        let param = <F::Param as SystemParam>::get_param(state, world);
        self.func.run(input, param)
    }
}
// ANCHOR_END: function_system

// ANCHOR: exclusive
/// A function that takes the whole world mutably: `fn setup(world: &mut World)`.
pub trait ExclusiveSystemParamFunction<Marker>: 'static {
    type Out;
    fn run(&mut self, world: &mut World) -> Self::Out;
}

impl<Func, Out> ExclusiveSystemParamFunction<fn(&mut World) -> Out> for Func
where
    Func: FnMut(&mut World) -> Out + 'static,
    Out: 'static,
{
    type Out = Out;

    fn run(&mut self, world: &mut World) -> Out {
        self(world)
    }
}

/// An exclusive function as a system: it conflicts with every other system.
pub struct ExclusiveFunctionSystem<Marker, F> {
    func: F,
    name: String,
    access: Access,
    _marker: PhantomData<fn() -> Marker>,
}

impl<Marker, F> System for ExclusiveFunctionSystem<Marker, F>
where
    Marker: 'static,
    F: ExclusiveSystemParamFunction<Marker>,
{
    type In = ();
    type Out = F::Out;

    fn name(&self) -> &str {
        &self.name
    }

    fn initialize(&mut self, _: &mut World) {
        self.access = Access::new(&self.name);
        self.access.set_exclusive();
    }

    fn access(&self) -> &Access {
        &self.access
    }

    fn run(&mut self, _: (), world: &mut World) -> F::Out {
        self.func.run(world)
    }
}
// ANCHOR_END: exclusive

// ANCHOR: into_system
/// Anything that can become a system with input `In` and output `Out`.
/// `Marker` keeps the three blanket impls below apart.
pub trait IntoSystem<In, Out, Marker>: Sized {
    type System: System<In = In, Out = Out>;

    fn into_system(this: Self) -> Self::System;

    /// Run `self`, then `next` with the output of `self` as its input.
    fn pipe<B, Final, MarkerB>(self, next: B) -> PipeSystem<Self::System, B::System>
    where
        B: IntoSystem<Out, Final, MarkerB>,
    {
        PipeSystem::new(IntoSystem::into_system(self), IntoSystem::into_system(next))
    }
}

/// Tag: the impl for functions of system parameters.
#[derive(Debug, Clone, Copy)]
pub struct IsFunctionSystem;

/// Tag: the impl for functions of `&mut World` (Bevy 0.14–0.19; see Chapter 11).
#[derive(Debug, Clone, Copy)]
pub struct IsExclusiveFunctionSystem;

impl<Marker, F> IntoSystem<F::In, F::Out, (IsFunctionSystem, Marker)> for F
where
    Marker: 'static,
    F: SystemParamFunction<Marker>,
{
    type System = FunctionSystem<Marker, F>;

    fn into_system(func: Self) -> Self::System {
        FunctionSystem {
            func,
            name: short_type_name::<F>(),
            state: None,
            access: Access::default(),
            _marker: PhantomData,
        }
    }
}

impl<Marker, F> IntoSystem<(), F::Out, (IsExclusiveFunctionSystem, Marker)> for F
where
    Marker: 'static,
    F: ExclusiveSystemParamFunction<Marker>,
{
    type System = ExclusiveFunctionSystem<Marker, F>;

    fn into_system(func: Self) -> Self::System {
        ExclusiveFunctionSystem {
            func,
            name: short_type_name::<F>(),
            access: Access::default(),
            _marker: PhantomData,
        }
    }
}

/// A system is already a system.
impl<S: System> IntoSystem<S::In, S::Out, ()> for S {
    type System = S;

    fn into_system(this: Self) -> S {
        this
    }
}
// ANCHOR_END: into_system

// ANCHOR: pipe
/// Two systems run one after the other, the output of the first being the
/// input of the second: `parse.pipe(report)`.
pub struct PipeSystem<A, B> {
    a: A,
    b: B,
    name: String,
    access: Access,
}

impl<A: System, B: System<In = A::Out>> PipeSystem<A, B> {
    pub fn new(a: A, b: B) -> Self {
        let name = format!("{} -> {}", a.name(), b.name());
        PipeSystem {
            a,
            b,
            name,
            access: Access::default(),
        }
    }
}

impl<A: System, B: System<In = A::Out>> System for PipeSystem<A, B> {
    type In = A::In;
    type Out = B::Out;

    fn name(&self) -> &str {
        &self.name
    }

    fn initialize(&mut self, world: &mut World) {
        self.a.initialize(world);
        self.b.initialize(world);
        self.access = self.a.access().clone();
        self.access.extend(self.b.access());
    }

    fn access(&self) -> &Access {
        &self.access
    }

    fn run(&mut self, input: A::In, world: &mut World) -> B::Out {
        let middle = self.a.run(input, world);
        self.b.run(middle, world)
    }
}
// ANCHOR_END: pipe

impl World {
    /// Initialize and run a system once.
    pub fn run_system_once<Out, M>(
        &mut self,
        system: impl IntoSystem<(), Out, M>,
    ) -> Out {
        let mut system = IntoSystem::into_system(system);
        system.initialize(self);
        system.run((), self)
    }
}
