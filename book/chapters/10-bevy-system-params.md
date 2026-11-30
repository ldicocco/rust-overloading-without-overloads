# Chapter 10 · Inside Bevy I: System Parameters and Queries

Here is a function written in the style of a Bevy program:

```rust
fn movement(mut query: Query<(&mut Position, &Velocity)>, time: Res<Time>) {
    for (position, velocity) in &mut query {
        position.0 += velocity.0 * time.0;
    }
}

fn report(mut query: Query<(Entity, &Name, &Position)>, mut log: ResMut<Log>) {
    for (entity, name, position) in &mut query {
        log.0
            .push(format!("{:?} {} at {:.1}", entity, name.0, position.0));
    }
}

fn speed_up(mut time: ResMut<Time>) {
    time.0 *= 2.0;
}
```

Nobody in the program calls `movement`. You hand it to the engine, and the
engine calls it, once per frame, with a query over every entity that has a
`Position` and a `Velocity` and with the current `Time`. It does the same for
`report`, whose arguments have nothing in common with those of `movement`, and
for `speed_up`, which takes one argument. And before it runs any of them, it
already knows that `movement` reads `Time` while `speed_up` writes it, so the two
must not run at the same time, whereas `report` and `speed_up` touch different
data and could.

Chapter 7 built the core of this: a handler trait with a tag, one blanket impl
per arity, and an extractor trait that builds each argument from a context.
Bevy's extractors are called *system parameters*, and they do more than axum's.
They keep state between runs. They say, before running, what they will read and
write. And the values they produce borrow from the world, for exactly one run.
This chapter takes the parameter side apart, on `mini-bevy`, the miniature in
`code/crates/mini-bevy`; Chapter 11 follows a function all the way to a
scheduled system.

**In this chapter you will learn:**
- how a world stores resources, entities and components, and why spawning a
  tuple of components needs a `Component` marker trait
- the two-phase protocol of `SystemParam`: `init_state` and `init_access` once,
  `get_param` at every run
- what a generic associated type is, and why `Item<'w, 's>` needs one
- how `Res`, `ResMut` and `Local` implement the protocol, and why a tuple of
  parameters is a parameter
- how to write a system parameter of your own
- how `Query<D>` overloads on what you ask for (`&T`, `&mut T`, `Entity`,
  `Option<D>`, tuples), and why its `'static` bound sits on an impl rather than
  on a trait
- how access sets catch aliasing before a system ever runs, and what Bevy 0.20
  reports in the same situation

## The simulation

The functions above belong to a small simulation, the running example of this
chapter and the next (`code/examples/ch10_simulation.rs`). Three entities move
along a line; two resources, `Time` and `Log`, hold data that is not attached to
any entity:

```rust
#[derive(Debug)]
struct Position(f32);
struct Velocity(f32);
struct Name(&'static str);
impl Component for Position {}
impl Component for Velocity {}
impl Component for Name {}

/// Seconds per frame.
struct Time(f32);
#[derive(Default)]
struct Log(Vec<String>);
```

`Position`, `Velocity` and `Name` are *components*: values attached to entities.
`Time` and `Log` are *resources*: one value of each type, for the whole world.
The program builds an app, spawns three entities, adds the three systems as one
tuple and runs two frames:

```rust
let mut app = App::new();
app.insert_resource(Time(0.5))
    .insert_resource(Log::default());
app.world.spawn((Name("ant"), Position(0.0), Velocity(1.0)));
app.world.spawn((Name("rock"), Position(5.0)));
app.world.spawn((Name("bee"), Position(1.0), Velocity(4.0)));
app.add_systems((movement, report, speed_up));
app.update().update();
```

Before you run it, work out where the bee is after each frame. It starts at
`1.0` with velocity `4.0`. In the first frame the time step is `0.5`; then
`speed_up` doubles it for the second frame. The rock has no velocity: will
`movement` visit it?

```text
Entity(0) ant at 0.5
Entity(1) rock at 5.0
Entity(2) bee at 3.0
Entity(0) ant at 1.5
Entity(1) rock at 5.0
Entity(2) bee at 7.0
```

The bee moves by `2.0` and then by `4.0`. The rock stays where it is: it has a
`Position` but no `Velocity`, so the query `Query<(&mut Position, &Velocity)>`
skips it, while `report`'s query, which asks for a `Name` and a `Position`,
visits all three. The systems run in the order they were added, so `report` sees
positions after `movement` and before `speed_up`.

Everything in this program looks like Bevy, but it runs on `mini-bevy`. The
miniature keeps the types and traits of `bevy_ecs` 0.20.0 that make the
overloading work and leaves out everything else:

| | bevy_ecs 0.20.1 | mini-bevy |
|---|---|---|
| storage | archetype tables and sparse sets | one `RefCell` per resource and per component column |
| safety argument | `unsafe` code, justified by access sets | `RefCell` borrows, checked again by access sets |
| `SystemParam` | an `unsafe trait`; `get_param` gets an `UnsafeWorldCell` and returns a `Result` | a safe trait; `get_param` gets `&World` |
| execution | a multi-threaded executor | one system after the other; batches are only computed |
| not in the miniature | change detection, commands, messages, observers, filters | |

When the text says "Bevy", it means `bevy_ecs` 0.20.0, checked in its source;
every difference that matters for a section is pointed out there.

## The world: resources, entities and components

The world is a container with two halves. Resources are stored by type, one
value per type (`code/examples/ch10_world_and_bundles.rs`):

```rust
world.insert_resource(Gravity(9.8));
world.resource_mut::<Gravity>().0 = 1.6;
println!("gravity = {}", world.resource::<Gravity>().0);
```

Entities are rows. An `Entity` is just an index, and each component type has a
*column*, a `Vec<Option<T>>` indexed by entity, where `None` means "this entity
does not have one":

```rust
#[derive(Default)]
pub struct World {
    resources: HashMap<TypeId, RefCell<Box<dyn Any>>>,
    /// One column per component type: a `Vec<Option<T>>` indexed by entity.
    columns: HashMap<TypeId, RefCell<Box<dyn Any>>>,
    entities: u32,
}
```

`spawn` creates a row and fills in the columns of the components it is given.
Look at what it accepts:

```rust
let a = world.spawn(Name("a")); //                            one component
let b = world.spawn((Name("b"), Position(1, 2))); //           a tuple
let c = world.spawn((Name("c"), (Position(3, 4), Health(9)))); // a nested tuple
let d = world.spawn(()); //                                    the empty bundle
```

One component, a tuple, a tuple inside a tuple, and an empty tuple. This is
overloading again, on the argument of one method, and you have seen its
machinery in Chapter 2: a trait with several impls. The program prints what
each entity ended up with:

```text
gravity = 1.6
Entity(0): name Some("a"), position None, health None
Entity(1): name Some("b"), position Some((1, 2)), health None
Entity(2): name Some("c"), position Some((3, 4)), health Some(9)
Entity(3): name None, position None, health None
4 entities
```

### Bundles

The trait is `Bundle`, and `mini-bevy` implements it in exactly two ways:

```rust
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
```

A component is a bundle; a tuple of bundles is a bundle. Because the tuple impl
only asks its elements to be bundles, tuples nest: `(Name("c"), (Position(3, 4),
Health(9)))` is a pair whose second element is itself a pair. The impls for
tuples of 0 to 12 elements come from `all_tuples!`, the procedural macro of
Chapter 13, which invokes `impl_bundle_tuple!` once per arity.

What is `Component` for? It is a trait with no methods, and you implement it with
one empty line per type (`impl Component for Position {}`; Bevy derives it).
Try to do without it. The obvious way to say "any value is a bundle of one
component" is a blanket impl over every type
(`code/compile_fail/ch10_bundle_overlap.rs`):

```rust
/// Any value is a bundle of one component...
impl<C: 'static> Bundle for C {
    fn insert(self, _world: &mut World) {}
}

/// ...and a pair of bundles is a bundle.
impl<A: Bundle, B: Bundle> Bundle for (A, B) {
    fn insert(self, world: &mut World) {
        self.0.insert(world);
        self.1.insert(world);
    }
}
```

The compiler rejects it:

```text
error[E0119]: conflicting implementations of trait `Bundle` for type `(_, _)`
  --> compile_fail/ch10_bundle_overlap.rs:18:1
   |
13 | impl<C: 'static> Bundle for C {
   | ----------------------------- first implementation here
...
18 | impl<A: Bundle, B: Bundle> Bundle for (A, B) {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation for `(_, _)`
```

Read the two labels. "first implementation here" points at the blanket impl,
"conflicting implementation for `(_, _)`" at the tuple impl, and the title names
the type on which they collide: a pair of anything. A pair is a type, and a type
that is `'static` is covered by `impl<C: 'static> Bundle for C`. So for
`(Position, Health)` there would be two impls: "a pair of bundles" and "one
component that happens to be a pair". That is the overlap of Chapter 6, in a new
place.

With the marker trait, the first impl covers only types that implement
`Component`, and the two impls no longer overlap. The compiler can see that,
because of the crate-local negative reasoning you met in Chapter 6: `Component`
belongs to this crate and no tuple implements it here; a tuple belongs to no
crate, so the orphan rules forbid any other crate to write
`impl Component for (A, B)`. The set of tuples that implement `Component` is
known, and it is empty. Bevy relies on the same reasoning: in bevy_ecs 0.20.1,
`src/bundle/impls.rs` contains `unsafe impl<C: Component> Bundle for C`, and the
same file generates the tuple impls, for 0 to 15 elements, with
`all_tuples_enumerated!` from the `variadics_please` crate.

### When a type is not a component

What happens when you forget the one-line impl
(`code/compile_fail/ch10_not_a_component.rs`)?

```rust
pub fn caller(world: &mut World) -> Entity {
    world.spawn((Position(0), Score(10)))
}
```

```text
error[E0277]: the trait bound `(Position, Score): Bundle` is not satisfied
  --> compile_fail/ch10_not_a_component.rs:12:17
   |
12 |     world.spawn((Position(0), Score(10)))
   |           ----- ^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Bundle` is not implemented for `(Position, Score)`
   |           |
   |           required by a bound introduced by this call
   |
   = help: the following other types implement trait `Bundle`:
             (T₁, T₂, …, Tₙ) up to tuples of arity 12
           and 5 others
note: required by a bound in `World::spawn`
  --> crates/mini-bevy/src/world.rs:77:21
   |
39 | impl World {
...
77 |     pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
   |                     ^^^^^^ required by this bound in `World::spawn`
```

This diagnostic is typical of tuple-based overloading, so it is worth reading
slowly. The title names the whole tuple, `(Position, Score)`, not `Score`. The
compiler was asked to prove `(Position, Score): Bundle`, found no impl that
applies, and reports the goal it was given. It does not say which element is at
fault; it cannot, because "not a bundle" is the whole story from its point of
view. The help line lists the impls that do exist, and abbreviates the tuple
impls as `(T₁, T₂, …, Tₙ) up to tuples of arity 12`: rustc recognizes a family
of impls generated for tuples and summarizes it. The note points into the
library, at the bound on `spawn`; the line `impl World {` above it, followed by
`...`, only shows which `impl` block the method belongs to. To find the culprit,
you check each element:
`Position` implements `Component`, `Score` does not. Chapter 18 shows helpers
that make the compiler do this element by element.

## System parameters: a protocol in two phases

In the framework of Chapter 7, an extractor was one function: given the
context, build a value or fail. A system parameter needs three things that
function cannot express.

- **State that survives between runs.** A system that counts its own runs needs
  somewhere to keep the count, and that place must belong to the system, not to
  the world.
- **A declaration of what it touches, before it runs.** The scheduler needs to
  know that `movement` reads `Time` and `speed_up` writes it, to keep them apart.
  It must know before running either of them.
- **Values that borrow.** `Res<Time>` is not a copy of the time; it is a borrow
  of the resource stored in the world, valid for one run.

Here is the trait (`code/crates/mini-bevy/src/param.rs`):

```rust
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
```

Take it one item at a time.

`type State: 'static` is the data the parameter keeps between runs. For most
parameters it is `()`. For a counter it is the count; for a query in Bevy it is
a cache of which tables match.

`type Item<'w, 's>` is the value the system actually receives. It is a
*generic associated type* (GAT): an associated type with parameters of its own,
here two lifetimes. An ordinary associated type, like `Iterator::Item`, is one
type per impl. A generic associated type is a family of types, one per choice of
its parameters. `Res<Time>`'s item for a run that borrows the world for `'w` is
`Res<'w, Time>`; for the next run, with a different borrow, it is another
`Res<'w2, Time>`. The two lifetimes say where an item may borrow from: `'w` is
the borrow of the world, `'s` the borrow of the parameter's own state. The
bound `SystemParam<State = Self::State>` says that an item is itself a system
parameter with the same state; Chapter 11 needs this to treat "the items of a
function's parameters" as a parameter again.

`init_state` creates the state, and `init_access` records, in an `Access`, what
the parameter reads and writes. Both run once, when the system is initialized.
`get_param` runs at every run: it borrows the state for `'s` and the world for
`'w` and produces the item.

![The two phases of a system parameter. Initialization creates the state and the access set, and is where conflicts are detected; every run borrows the state for `'s` and the world for `'w` and produces an item.](../images/ch10-param-protocol.svg)

### The protocol, by hand

Nothing about this protocol is hidden: you can drive it yourself
(`code/examples/ch10_param_protocol.rs`). The parameters of an imaginary system
`fn tick(time: Res<Time>, count: Local<u32>)` form one tuple type:

```rust
/// The parameters of an imaginary system `fn tick(time: Res<Time>, count:
/// Local<u32>)`, as one tuple type. A type needs its lifetimes spelled out to
/// be named here; `'static` will do, since only `Item` is ever handed out.
type Params = (Res<'static, Time>, Local<'static, u32>);
```

Phase one creates the state and the access set:

```rust
// Phase 1, once, when the schedule is initialized.
let mut state = <Params as SystemParam>::init_state(&mut world);
let mut access = Access::new("tick");
<Params as SystemParam>::init_access(&state, &mut access, &world);
```

Already, before anything runs, the access set can answer questions. A system
that only reads `Time` could run alongside `tick`; one that writes `Time` could
not:

```rust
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
```

Phase two produces the items, three times:

```rust
// Phase 2, at every run.
for run in 1..=3 {
    let (time, mut count) = <Params as SystemParam>::get_param(&mut state, &world);
    *count += 1;
    println!("run {run}: time = {}, count = {}", time.0, *count);
}
```

Finally the program prints two types: the parameter type and its item type.

```rust
println!("{}", type_name::<Params>());
println!("{}", type_name::<SystemParamItem<'_, '_, Params>>());
```

Predict the output. Does `count` start again at 1 on every run? What do the two
type names look like?

```text
may run alongside a reader of Time: true
may run alongside a writer of Time: false
run 1: time = 0.5, count = 1
run 2: time = 0.5, count = 2
run 3: time = 0.5, count = 3
(mini_bevy::param::Res<'_, ch10_param_protocol::Time>, mini_bevy::param::Local<'_, u32>)
(mini_bevy::param::Res<'_, ch10_param_protocol::Time>, mini_bevy::param::Local<'_, u32>)
```

The count goes 1, 2, 3: it lives in `state`, which the loop borrows again at
each run, so it survives. And the two types print the same. `Params` is
`(Res<'static, Time>, Local<'static, u32>)`; its item for one run is
`(Res<'w, Time>, Local<'s, u32>)` for that run's `'w` and `'s`. They differ only
in their lifetimes, and `type_name` does not print lifetimes: it shows `'_`
instead. (The exact text of `type_name` is not guaranteed by Rust; it is stable
for a pinned compiler, which is why the book can show it.) That is the whole
relation between a parameter and its item: the same type, with the lifetimes of
one particular run.

### What Bevy adds

Bevy's trait, in bevy_ecs 0.20.1 `src/system/system_param.rs`, has the same
skeleton and more around it. Abridged, with documentation removed:

```rust
pub unsafe trait SystemParam: Sized {
    type State: Send + Sync + 'static;
    type Item<'world, 'state>: SystemParam<State = Self::State>;
    fn init_state(world: &mut World) -> Self::State;
    fn init_access(
        state: &Self::State,
        system_meta: &mut SystemMeta,
        system_access: &mut SystemAccess,
        world: &mut World,
    );
    fn apply(state: &mut Self::State, system_meta: &SystemMeta, world: &mut World) {}
    fn queue(state: &mut Self::State, system_meta: &SystemMeta, world: DeferredWorld) {}
    unsafe fn get_param<'world, 'state>(
        state: &'state mut Self::State,
        system_meta: &SystemMeta,
        world: UnsafeWorldCell<'world>,
        change_tick: Tick,
    ) -> Result<Self::Item<'world, 'state>, SystemParamValidationError>;
}
```

The trait is `unsafe` to implement because `get_param` receives an
`UnsafeWorldCell`, a handle that can produce `&mut` references to any part of the
world; an impl promises that it only touches what its `init_access` declared.
The state must be `Send + Sync`, because systems may run on any thread. `apply`
and `queue` serve deferred work such as commands. And `get_param` returns a
`Result`: a parameter whose data is missing makes the system fail validation
instead of panicking. `mini-bevy`'s `Res` asserts in `init_access` that its
resource exists, which is simpler and stricter.

> [!NOTE]
> The protocol has changed shape over Bevy's releases, while its idea stayed
> the same. Up to bevy_ecs 0.16, `init_state` also received the system's
> metadata and registered the accesses itself; 0.17 split the registration into
> `init_access`. A separate `validate_param` existed from 0.15 to 0.18; since
> 0.19 validation is part of `get_param`. Chapter 11 collects these changes in a
> table, each checked in the published sources.

## Res, ResMut and Local

Here is the shared-access parameter in full:

```rust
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
```

`Res<'w, T>` wraps a `Ref<'w, T>`, the guard of a `RefCell` borrow, and
dereferences to `T`. Its state is `()`: it needs nothing between runs. Its item
for a run is `Res<'w, T>` with that run's world lifetime. `init_access` registers
a read of `T` (after checking that the resource exists), and `get_param` borrows
the resource. `ResMut` is the same with `RefMut` and a write.

`Local` is the parameter with real state:

```rust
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
```

Its state is a `T`, created with `T::default()`, and its item borrows that
state: `Local<'s, T>` wraps `&'s mut T`. Notice which lifetime it uses. The value
lives in the parameter's state, which belongs to the system, not in the world;
so it borrows for `'s`. That is the reason the item type has two lifetimes at
all.

What does "belongs to the system" mean in practice? Here are two systems with
local state (`code/examples/ch10_local_state.rs`):

```rust
fn counter(mut calls: Local<u32>, mut log: ResMut<Log>) {
    *calls += 1;
    log.0.push(format!("counter has run {} time(s)", *calls));
}
```

```rust
/// A `Local` can hold anything with a `Default`: here, what the system saw last.
fn history(mut previous: Local<Option<usize>>, mut log: ResMut<Log>) {
    let now = log.0.len();
    log.0.push(format!(
        "history: log had {now} line(s), previously {:?}",
        *previous
    ));
    *previous = Some(now);
}
```

The schedule contains `counter` twice:

```rust
let mut schedule = Schedule::new();
schedule.add_systems((counter, history, counter));
schedule.run(&mut world);
schedule.run(&mut world);
```

Before you run it: does the second `counter` continue the count of the first, or
does it have its own?

```text
counter has run 1 time(s)
history: log had 1 line(s), previously None
counter has run 1 time(s)
counter has run 2 time(s)
history: log had 4 line(s), previously Some(1)
counter has run 2 time(s)
```

Each `counter` counts 1, 2. Adding a function to a schedule creates a *system*
from it, and the system owns the state of its parameters. The same function
added twice gives two systems and two states. A `Local` is not a `static`
variable of the function; it is a field of the system. Bevy's `Local` is
declared in `src/system/system_param.rs` as
`pub struct Local<'s, T: FromWorld + Send + 'static>(pub(crate) &'s mut T)`:
the same shape, with `FromWorld` in place of `Default`.

## A tuple of parameters is a parameter

Chapter 7's handlers took several extractors, and the framework extracted them
one by one. Bevy goes one step further: a tuple of parameters is itself a
parameter. Here is the impl, generated for tuples of 0 to 12 elements:

```rust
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
```

Each piece is the tuple of the pieces. The state of `(P0, P1)` is
`(P0::State, P1::State)`. Its accesses are the accesses of `P0` followed by
those of `P1`, recorded in the same `Access`, which is how a conflict between
two parameters of one system is detected (see *Access sets* below). Its item is
the tuple of the items, and `get_param` builds it by splitting the borrow of the
state tuple into borrows of its fields and calling each element's `get_param`.

This impl is what made `type Params = (Res<'static, Time>, Local<'static, u32>)`
work in the hand-driven example. It is also what Chapter 11 builds on: when a
function becomes a system, all its arguments together are treated as one
parameter, their tuple. And because the impl only asks its elements to be
parameters, tuples nest, which lets a system take more parameters than the arity
limit (Exercise 2 of Chapter 11). Bevy generates the same impls with
`all_tuples!(#[doc(fake_variadic)] impl_system_param_tuple, 0, 16, P)` in
`src/system/system_param.rs`; Chapter 13 explains the `fake_variadic`
attribute.

## Writing your own parameter

The protocol is open: any crate can implement `SystemParam` for its own types,
and a system can then ask for them like any other argument. Let us write one that
Bevy users know in another form: a reader of messages
(`code/examples/ch10_custom_param.rs`). A resource stores every message sent so
far; a reader hands each system only the messages that arrived since that system
last read:

```rust
/// A resource: every message ever sent, in order.
struct Messages<T>(Vec<T>);

/// A system parameter: the messages this system has not seen yet.
struct Reader<'w, 's, T: 'static> {
    messages: Res<'w, Messages<T>>,
    cursor: &'s mut usize,
}

impl<T: 'static> Reader<'_, '_, T> {
    fn read(&mut self) -> &[T] {
        let unread = &self.messages.0[*self.cursor..];
        *self.cursor = self.messages.0.len();
        unread
    }
}
```

The reader borrows the resource for `'w` and a cursor for `'s`. The cursor is
the position up to which this system has read, and it must persist between runs
and differ from system to system: exactly what a parameter's state is for. The
impl delegates the rest to `Res`:

```rust
impl<T: 'static> SystemParam for Reader<'_, '_, T> {
    // One cursor per system, kept between runs (like `Local<usize>`).
    type State = usize;
    type Item<'w, 's> = Reader<'w, 's, T>;

    fn init_state(_: &mut World) -> usize {
        0
    }

    // Reading the messages is reading the resource: delegate.
    fn init_access(_: &usize, access: &mut Access, world: &World) {
        <Res<Messages<T>> as SystemParam>::init_access(&(), access, world);
    }

    fn get_param<'w, 's>(cursor: &'s mut usize, world: &'w World) -> Reader<'w, 's, T> {
        let messages = <Res<Messages<T>> as SystemParam>::get_param(&mut (), world);
        Reader { messages, cursor }
    }
}
```

`init_access` reads the resource, so it asks `Res<Messages<T>>` to register its
access. `get_param` asks `Res` for its item too, passing `&mut ()` as `Res`'s
(empty) state, and pairs it with the cursor. Three systems use it:

```rust
fn send(mut messages: ResMut<Messages<String>>, mut n: Local<u32>) {
    *n += 1;
    messages.0.push(format!("ping {}", *n));
    if n.is_multiple_of(2) {
        messages.0.push(format!("pong {}", *n));
    }
}

fn print_new(mut reader: Reader<String>) {
    println!("print_new sees {:?}", reader.read());
}

fn print_every_other(mut reader: Reader<String>, mut skip: Local<bool>) {
    *skip = !*skip;
    if !*skip {
        println!("print_every_other sees {:?}", reader.read());
    }
}
```

`send` adds a ping every frame and a pong every second frame;
`print_every_other` reads only every other frame. Predict what each reader sees
in frames 1 to 3:

```text
-- frame 1
print_new sees ["ping 1"]
-- frame 2
print_new sees ["ping 2", "pong 2"]
print_every_other sees ["ping 1", "ping 2", "pong 2"]
-- frame 3
print_new sees ["ping 3"]
```

`print_new` sees exactly the new messages each frame. `print_every_other` skips
frame 1, and in frame 2 receives everything since its cursor, which is still at
0: the backlog of both frames. Two systems read the same resource with two
independent cursors, because each system has its own state.

Bevy's `MessageReader` (bevy_ecs 0.20.1, `src/message/message_reader.rs`) is
this parameter, grown up: a struct with a field
`reader: Local<'s, MessageCursor<M>>` and a field
`messages: Res<'w, Messages<M>>`, and `#[derive(SystemParam)]` on top. The derive
writes the impl you just wrote by hand: a parameter made of parameters, with its
state and accesses assembled from theirs.

## Queries: overloading on what you ask for

Resources are the easy half of the world. Most of a Bevy program's data lives in
components, and systems reach it through `Query`. A query is overloaded on its
type parameter: `Query<&Name>`, `Query<(&mut Position, &Velocity)>` and
`Query<(Entity, &Name, Option<&Velocity>)>` are one type, `Query<D>`, with three
choices of `D`. What `D` may be is decided by a trait:

```rust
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
```

Two generic associated types again. `Fetch<'w>` is what the query holds while
it is alive: the borrows of the component columns it needs. `Item<'f>` is what it
yields for one entity, borrowed from the fetch for `'f`. The `where Self: 'f`
on `Item` is a bound the compiler asks for on generic associated types like this
one; it says that the item may only exist while `Self` is valid. `init_access`
says what the query data reads or writes; `fetch` takes the borrows; `iter`
produces one element per entity, `Some(item)` when the entity matches and `None`
when it does not.

The two central impls are for shared and exclusive references to a component:

```rust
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
```

`&T` borrows the column of `T` with a `Ref`, registers a read, and yields
`&'f T` for every entity whose slot is filled. `&mut T` borrows it with a
`RefMut`, registers a write, and yields `&'f mut T`. A column that does not
exist yet (no entity ever had a `T`) gives `None` for everyone, and `padded`
extends a short column to one element per entity. Two more impls, in the same
file, cover `Entity` (every entity matches, and the item is its id) and
`Option<D>` (every entity matches, and the item is `None` where `D` would not
match).

A tuple of query data matches the entities that match every element:

```rust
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
```

It fetches every element, iterates over all of them in step, and keeps an entity
only when every element produced an item. The empty tuple, `()`, matches every
entity. Finally, `Query` itself is a system parameter that holds the fetch:

```rust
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
```

Here are four systems with four queries (`code/examples/ch10_queries.rs`):

```rust
fn names(mut query: Query<&Name>) {
    let all: Vec<&str> = query.iter_mut().map(|name| name.0).collect();
    println!("names: {all:?}");
}

fn moving(mut query: Query<(&Name, &mut Position, &Velocity)>) {
    for (name, position, velocity) in &mut query {
        position.0 += velocity.0;
        println!("moving: {} to {}", name.0, position.0);
    }
}

fn everyone(mut query: Query<(Entity, &Name, Option<&Velocity>)>) {
    for (entity, name, velocity) in &mut query {
        println!(
            "everyone: {entity:?} {} {:?}",
            name.0,
            velocity.map(|v| v.0)
        );
    }
}

fn count(mut query: Query<()>) {
    println!("count: {} entities match `()`", query.iter_mut().count());
}
```

and the world they run on:

```rust
let mut world = World::new();
world.spawn((Name("ant"), Position(0), Velocity(1)));
world.spawn((Name("rock"), Position(5)));
world.spawn((Name("bee"), Position(1), Velocity(3)));
world.spawn(Velocity(9)); // no name, no position
```

Before you run it, decide which entities each system visits. Which ones have a
`Name`? Which have both a position and a velocity? What does `everyone` print
for the rock? How many entities match `()`?

```text
names: ["ant", "rock", "bee"]
moving: ant to 1
moving: bee to 4
everyone: Entity(0) ant Some(1)
everyone: Entity(1) rock None
everyone: Entity(2) bee Some(3)
count: 4 entities match `()`
```

`names` visits the three named entities and not the fourth. `moving` visits the
ant and the bee: the rock lacks a velocity, the last entity lacks a name and a
position. `everyone` visits the three named entities, with `None` for the rock's
velocity: `Option<&Velocity>` matches every entity, so only `Entity` and `&Name`
filter. And `()` matches all four.

### Iteration without a lending iterator

Look again at `moving`: inside one loop it holds `&mut Position` for the ant,
then `&mut Position` for the bee, and nothing stops it from collecting both into
a `Vec`. How can an iterator hand out several mutable references into the same
column?

The same way `slice::iter_mut` does. `Query::iter_mut` borrows the query mutably
for some `'a` and yields items that borrow for that same `'a`. The items do not
borrow from each other or from the iterator; they borrow from the query, and the
query's column has been split, slot by slot, by `Vec::iter_mut`. Distinct slots
are distinct places, so the references never alias. This is why the impl for
`&mut T` iterates over `column.iter_mut()` rather than indexing the column
repeatedly: indexing would have to borrow the whole column for each item. An
iterator whose items borrowed from the iterator itself would be a *lending*
iterator, which the `Iterator` trait cannot express; the query avoids needing
one.

### What a query cannot ask for

`QueryData` has impls for references to components, not for components. Here is
a system that forgets the `&` (`code/compile_fail/ch10_not_query_data.rs`):

```rust
pub fn movement(_query: Query<Position>) {}
```

The compiler reports the error twice, once for the type in the signature and once
for the binding of the argument; here is the first:

```text
error[E0277]: the trait bound `Position: QueryData` is not satisfied
   --> compile_fail/ch10_not_query_data.rs:10:25
    |
 10 | pub fn movement(_query: Query<Position>) {}
    |                         ^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `QueryData` is not implemented for `Position`
   --> compile_fail/ch10_not_query_data.rs:6:1
    |
  6 | pub struct Position(pub f32);
    | ^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `QueryData`:
              &T
              &mut T
              ()
              (D0,)
              (D0, D1)
              (D0, D1, D2)
              (D0, D1, D2, D3)
              (D0, D1, D2, D3, D4)
            and 5 others
note: required by a bound in `Query`
   --> crates/mini-bevy/src/query.rs:198:29
    |
198 | pub struct Query<'w, 's, D: QueryData> {
    |                             ^^^^^^^^^ required by this bound in `Query`
```

This time the error is detected in the signature itself, before the function is
used as a system: the struct `Query<'w, 's, D: QueryData>` has a bound, and a
signature that names `Query<Position>` is not well formed. The first help
points at the definition of `Position`, the type that lacks the impl; the second
lists the types that do implement the trait, and the first of them is the fix:
`&T`.

Bevy's `QueryData` (bevy_ecs 0.20.1, `src/query/fetch.rs`) is an `unsafe trait`
with more machinery (a read-only variant, a state, archetype matching), and its
item has two lifetimes, `Item<'w, 's>`. The item of `&T` is `&'w T`; the item of
`&mut T` is not a plain reference but `Mut<'w, T>`, a smart pointer that records
when the component is changed, for change detection. Bevy's `Query` also takes a
second type parameter, a filter such as `With<T>` or `Without<T>`, and its tuple
impls go up to 15 elements.

## Why the `'static` bound sits on an impl

There is a puzzle hidden in `Query<&Name>`. What is the lifetime of that `&`?

The rules of lifetime elision say that, in a function signature, every elided
lifetime in an argument's type becomes a fresh lifetime parameter of the
function. So `fn names(mut query: Query<&Name>)` means
`fn names<'a>(mut query: Query<'_, '_, &'a Name>)`. On the other hand, the
`SystemParam` impl above reads
`impl<D: QueryData + 'static> SystemParam for Query<'_, '_, D>`: for `Query` to be
a parameter, `D` must be `'static`, so `&'a Name` requires `'a = 'static`. How can
a lifetime parameter that any caller could choose be required to be `'static`?

It can, because nobody calls `names` with a chosen lifetime; the scheduler uses
it as a system, and when Chapter 11's machinery infers the parameter types of
`names`, `'a` is a variable the compiler is free to set to `'static`. It never
becomes the lifetime of a real reference: `&'static Name` is only the *name* of
the query data, a description of what to fetch. The actual items have the
lifetime `'f` of one iteration, as the impl for `&T` shows.

But that only works because the `'static` requirement is placed where inference
can satisfy it. Put it on the trait instead, so that query data must always be
`'static`, and see what happens (`code/compile_fail/ch10_static_on_trait.rs`):

```rust
pub trait QueryData: 'static {}
impl<T: 'static> QueryData for &'static T {}

pub struct Query<D: QueryData>(PhantomData<D>);
```

```rust
pub fn movement(_query: Query<&Position>) {}
```

The function is rejected on its own, without being used anywhere:

```text
error: incompatible lifetime on type
  --> compile_fail/ch10_static_on_trait.rs:17:25
   |
17 | pub fn movement(_query: Query<&Position>) {}
   |                         ^^^^^^^^^^^^^^^^
   |
note: because this has an unmet lifetime requirement
  --> compile_fail/ch10_static_on_trait.rs:13:21
   |
13 | pub struct Query<D: QueryData>(PhantomData<D>);
   |                     ^^^^^^^^^ introduces a `'static` lifetime requirement
note: the anonymous lifetime defined here...
  --> compile_fail/ch10_static_on_trait.rs:17:31
   |
17 | pub fn movement(_query: Query<&Position>) {}
   |                               ^^^^^^^^^
note: ...does not necessarily outlive the static lifetime introduced by the compatible `impl`
  --> compile_fail/ch10_static_on_trait.rs:11:1
   |
11 | impl<T: 'static> QueryData for &'static T {}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Read it in order. The error, "incompatible lifetime on type", points at
`Query<&Position>` in the signature. The first note points at the struct's
bound, `D: QueryData`, which "introduces a `'static` lifetime requirement",
because the only impl is for `&'static T`. The second note points at the
anonymous lifetime of `&Position`, "defined here", in the signature. The third
says that this lifetime "does not necessarily outlive the static lifetime"
demanded by the impl. A signature must be well formed for every lifetime its
callers might choose, and with the requirement on the struct's bound, it would
only be well formed for `'static`.

So `mini-bevy` keeps the struct's bound free of lifetimes (`QueryData` is
implemented for `&T` of any lifetime) and puts `'static` on the impl that turns
a query into a system parameter, where it is checked only when the function
becomes a system. Bevy does exactly the same: in `src/system/system_param.rs`,
`unsafe impl<D: QueryData + 'static, F: QueryFilter + 'static> SystemParam for
Query<'_, '_, D, F>`.

## Access sets: a borrow checker before the first run

Every parameter registers its accesses in an `Access`:

```rust
/// The reads and writes of one system.
#[derive(Debug, Clone, Default)]
pub struct Access {
    /// The system's name, for error messages.
    system: String,
    /// Every type read or written.
    entries: BTreeMap<Key, Entry>,
    /// An exclusive system: it may touch anything.
    exclusive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Resource(TypeId),
    Component(TypeId),
}

#[derive(Debug, Clone)]
struct Entry {
    mode: Mode,
    /// How the system asked for it: `Res<Score>`, `&mut Position`.
    param: String,
    /// What it is: `Score`, `Position`.
    data: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Read,
    Write,
}

impl Access {
    pub fn new(system: &str) -> Access {
        Access {
            system: system.to_string(),
            ..Access::default()
        }
    }

    pub fn add_resource_read<T: 'static>(&mut self) {
        let data = short_type_name::<T>();
        self.add(
            Key::Resource(TypeId::of::<T>()),
            Mode::Read,
            format!("Res<{data}>"),
            data,
        );
    }

    pub fn add_resource_write<T: 'static>(&mut self) {
        let data = short_type_name::<T>();
        self.add(
            Key::Resource(TypeId::of::<T>()),
            Mode::Write,
            format!("ResMut<{data}>"),
            data,
        );
    }

    pub fn add_component_read<T: 'static>(&mut self) {
        let data = short_type_name::<T>();
        self.add(
            Key::Component(TypeId::of::<T>()),
            Mode::Read,
            format!("&{data}"),
            data,
        );
    }

    pub fn add_component_write<T: 'static>(&mut self) {
        let data = short_type_name::<T>();
        self.add(
            Key::Component(TypeId::of::<T>()),
            Mode::Write,
            format!("&mut {data}"),
            data,
        );
    }

    pub fn set_exclusive(&mut self) {
        self.exclusive = true;
    }

    pub fn is_exclusive(&self) -> bool {
        self.exclusive
    }

    /// Record an access. Two reads of the same data are fine; anything else
    /// would create a mutable borrow that aliases another borrow.
    fn add(&mut self, key: Key, mode: Mode, param: String, data: String) {
        if let Some(previous) = self.entries.get(&key) {
            assert!(
                mode == Mode::Read && previous.mode == Mode::Read,
                "system `{}`: {param} conflicts with {} in the same system",
                self.system,
                previous.param
            );
            return;
        }
        self.entries.insert(key, Entry { mode, param, data });
    }

    /// Merge the accesses of another system (for a pipe of two systems, which
    /// run one after the other and so never conflict with each other).
    pub fn extend(&mut self, other: &Access) {
        for (key, entry) in &other.entries {
            // Keep a write already recorded: it is the stronger access.
            if self
                .entries
                .get(key)
                .is_none_or(|mine| mine.mode == Mode::Read)
            {
                self.entries.insert(*key, entry.clone());
            }
        }
        self.exclusive |= other.exclusive;
    }

    /// The independence relation of the scheduler: two systems may run at the
    /// same time if neither writes what the other reads or writes.
    pub fn is_compatible(&self, other: &Access) -> bool {
        self.conflicts_with(other).is_empty()
    }

    /// The data that both systems touch, at least one of them mutably.
    pub fn conflicts_with(&self, other: &Access) -> Vec<String> {
        if self.exclusive || other.exclusive {
            return vec!["World".to_string()];
        }
        self.entries
            .iter()
            .filter_map(|(key, mine)| {
                let theirs = other.entries.get(key)?;
                let conflict = mine.mode == Mode::Write || theirs.mode == Mode::Write;
                conflict.then(|| mine.data.clone())
            })
            .collect()
    }
}
```

An `Access` maps each piece of data (a resource type or a component type) to a
mode, read or write, and remembers how the system asked for it, for error
messages. `add` is the heart of it: a second read of the same data is fine;
anything involving a write fails its `assert!`, which panics. That is the rule
of Rust's references, *shared XOR mutable*, applied to the parameters of one
system: many readers or one writer, never both.

Here are four systems, three of which break the rule
(`code/examples/ch10_access_conflicts.rs`):

```rust
fn two_readers(
    a: Res<Score>,
    b: Res<Score>,
    _p: Query<&Position>,
    _q: Query<&Position>,
) {
    assert_eq!(a.0, b.0);
}

fn reader_and_writer(_read: Res<Score>, _write: ResMut<Score>) {}

fn aliasing_query(_query: Query<(&Position, &mut Position)>) {}

fn two_queries(_read: Query<&Position>, _write: Query<&mut Position>) {}
```

A helper runs each one and catches the panic, to print its message:

```rust
/// Initialize and run a system; report the panic message if it panics.
fn try_run<M>(world: &mut World, name: &str, system: impl IntoSystem<(), (), M>) {
    match panic::catch_unwind(AssertUnwindSafe(|| world.run_system_once(system))) {
        Ok(()) => println!("{name}: ran"),
        Err(payload) => {
            let message = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied())
                .unwrap_or_default();
            println!("{name}: panicked: {message}");
        }
    }
}
```

```rust
try_run(&mut world, "two_readers", two_readers);
try_run(&mut world, "reader_and_writer", reader_and_writer);
try_run(&mut world, "aliasing_query", aliasing_query);
try_run(&mut world, "two_queries", two_queries);
```

Which of the four will run? And for the ones that panic, will the panic come
from initialization or from the `RefCell` when the run borrows the data?

```text
two_readers: ran
reader_and_writer: panicked: system `reader_and_writer`: ResMut<Score> conflicts with Res<Score> in the same system
aliasing_query: panicked: system `aliasing_query`: &mut Position conflicts with &Position in the same system
two_queries: panicked: system `two_queries`: &mut Position conflicts with &Position in the same system
```

`two_readers` runs: two `Res<Score>` and two `Query<&Position>` are four reads.
The other three are refused by `init_access`, with messages naming both
parameters. The query `(&Position, &mut Position)` would hand out a shared and
an exclusive reference to the same component of the same entity, and two queries
in one system would do the same through two parameters; the access set sees both
cases alike, because the tuple impls of `QueryData` and `SystemParam` register
all accesses into the same `Access`.

The panics come from initialization, before `get_param` ever borrows a
`RefCell`. In `mini-bevy` the `RefCell`s would have caught the conflict anyway, a
moment later, with a less helpful "already borrowed" message. In Bevy there are
no `RefCell`s: `get_param` makes references out of an `UnsafeWorldCell`, and the
access sets are the *only* thing standing between a system and two aliasing
`&mut`. Their check is the safety argument of the whole engine, and it runs when
the schedule is initialized, at startup, instead of at the first unlucky frame.
Bevy reports the same conflicts with its own error codes, in panics raised during
`init_access`: `error[B0001]` for queries (`src/query/state.rs`) and
`error[B0002]` for resources and other parameters, as in
"`error[B0002]: ResMut<{}> in system {} conflicts with a previous system
parameter.`" (`src/system/system_param.rs`).

The same `Access` values answer the other question from the start of the
chapter, which systems may run *at the same time*. Two different systems that
touch the same data may both exist, as long as the scheduler keeps them apart.
That is the subject of Chapter 11.

## Common confusions

- **"A system parameter is the value my function receives."** It is a type that
  knows how to produce that value. The value is its `Item<'w, 's>` for one run:
  the same type with the lifetimes of that run.
- **"`Local<T>` is like a `static` inside the function."** It is a field of the
  system. The same function added twice is two systems, with two separate
  `Local`s, as `ch10_local_state` shows.
- **"`Query<&Position>` borrows the component for `'static`."** The `'static` is
  in `D`, a description of what to fetch. The items borrow from the query for the
  duration of one iteration.
- **"The access check is the borrow checker."** It applies the borrow checker's
  rule, shared XOR mutable, but it is ordinary code that runs when a system is
  initialized. The compiler never sees it; a conflict is a panic at startup, not
  a compile error.
- **"`spawn((a, b))` and `spawn(a)` must be different methods."** They are one
  method with a `Bundle` bound. The `Component` marker trait keeps the impl for
  single components apart from the impls for tuples.

## Summary

- A world stores resources by type and components in columns indexed by entity.
  `spawn` is overloaded through `Bundle`, implemented for every `Component` and
  for tuples of bundles; the marker trait `Component` keeps the two families
  apart, thanks to crate-local negative reasoning.
- A system parameter follows a two-phase protocol: `init_state` and
  `init_access` once, at initialization; `get_param` at every run. Its item is a
  generic associated type, `Item<'w, 's>`, borrowing the world for `'w` and the
  parameter's state for `'s`.
- `Res` and `ResMut` borrow resources; `Local` borrows the parameter's state,
  which belongs to the system. A tuple of parameters is a parameter.
- Any type can be a parameter: implement the protocol, usually by delegating to
  parameters you already have (Bevy derives this).
- `Query<D>` is overloaded through `QueryData`, implemented for `&T`, `&mut T`,
  `Entity`, `Option<D>` and tuples. Iteration splits the columns, so many items
  can be alive at once without a lending iterator.
- The `'static` bound of queries sits on the `SystemParam` impl, not on
  `QueryData`, so that a signature like `Query<&Position>` stays well formed.
- Accesses are recorded before a system runs. A conflict inside one system
  panics at initialization; in Bevy, those checks are what make the `unsafe`
  code sound.

## Exercises

1. Predict what `world.get::<Health>(e)` returns after
   `let e = world.spawn((Health(1), (Name("x"), Health(2))));` in `mini-bevy`,
   then check. What do you expect Bevy to do with a bundle that contains the same
   component type twice?
   *Hint:* follow `Bundle::insert` for nested tuples and look at what
   `World::insert` does with a component the entity already has. For Bevy, look
   for "duplicate" in bevy_ecs 0.20.1's `src/bundle/info.rs`.
2. Write a system parameter `Elapsed` whose `get` method returns the seconds
   since the system last called it, reading a resource `Clock(f32)` that holds
   the current time. Use it in two systems that call it at different rates.
   *Hint:* the state is an `Option<f32>`; delegate the access to
   `Res<Clock>`, as `Reader` does.
3. `Local<'s, T>` borrows the state for `'s`. Explain what would go wrong if its
   item were `Local<'w, T>`, borrowing for the world's lifetime instead, and why
   `Res<'w, T>` cannot borrow for `'s`.
   *Hint:* ask where each value lives, and who else may borrow it during a run.
4. On the world of `ch10_queries`, predict which entities and items you get from
   `Query<(Entity, Option<&Velocity>)>`, `Query<(&Name, &Velocity)>` and
   `Query<&Position>`. Then write the systems and check.
   *Hint:* `Option<D>` matches every entity; a tuple matches an entity only if
   every element does.
5. Implement `QueryData` for a type `Has<T>(PhantomData<T>)` whose item is a
   `bool`: whether the entity has a `T`. Use it in a query
   `Query<(&Name, Has<Frozen>)>`.
   *Hint:* the fetch can be the same as for `&T`; every entity matches, and the
   item says whether its slot is filled. Should it register an access?
