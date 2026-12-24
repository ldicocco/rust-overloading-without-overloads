# Inside Bevy I: System Parameters and Queries

Here is a function written in the style of a Bevy program:

```rust
{{#include ../../code/examples/ch10_simulation.rs:systems}}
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
{{#include ../../code/examples/ch10_simulation.rs:data}}
```

`Position`, `Velocity` and `Name` are *components*: values attached to entities.
`Time` and `Log` are *resources*: one value of each type, for the whole world.
The program builds an app, spawns three entities, adds the three systems as one
tuple and runs two frames:

```rust
{{#include ../../code/examples/ch10_simulation.rs:app}}
```

Before you run it, work out where the bee is after each frame. It starts at
`1.0` with velocity `4.0`. In the first frame the time step is `0.5`; then
`speed_up` doubles it for the second frame. The rock has no velocity: will
`movement` visit it?

```text
{{#include ../../code/output/ch10_simulation.txt}}
```

The bee moves by `2.0` and then by `4.0`. The rock stays where it is: it has a
`Position` but no `Velocity`, so the query `Query<(&mut Position, &Velocity)>`
skips it, while `report`'s query, which asks for a `Name` and a `Position`,
visits all three. The systems run in the order they were added, so `report` sees
positions after `movement` and before `speed_up`.

Everything in this program looks like Bevy, but it runs on `mini-bevy`. The
miniature keeps the types and traits of `bevy_ecs` 0.20.1 that make the
overloading work and leaves out everything else:

| | bevy_ecs 0.20.1 | mini-bevy |
|---|---|---|
| storage | archetype tables and sparse sets | one `RefCell` per resource and per component column |
| safety argument | `unsafe` code, justified by access sets | `RefCell` borrows, checked again by access sets |
| `SystemParam` | an `unsafe trait`; `get_param` gets an `UnsafeWorldCell` and returns a `Result` | a safe trait; `get_param` gets `&World` |
| execution | a multi-threaded executor | one system after the other; batches are only computed |
| not in the miniature | change detection, commands, messages, observers, filters | |

When the text says "Bevy", it means `bevy_ecs` 0.20.1, checked in its source;
every difference that matters for a section is pointed out there.

## The world: resources, entities and components

The world is a container with two halves. Resources are stored by type, one
value per type (`code/examples/ch10_world_and_bundles.rs`):

```rust
{{#include ../../code/examples/ch10_world_and_bundles.rs:resources}}
```

Entities are rows. An `Entity` is just an index, and each component type has a
*column*, a `Vec<Option<T>>` indexed by entity, where `None` means "this entity
does not have one":

```rust
{{#include ../../code/crates/mini-bevy/src/world.rs:world}}
```

`spawn` creates a row and fills in the columns of the components it is given.
Look at what it accepts:

```rust
{{#include ../../code/examples/ch10_world_and_bundles.rs:spawn}}
```

One component, a tuple, a tuple inside a tuple, and an empty tuple. This is
overloading again, on the argument of one method, and you have seen its
machinery in Chapter 2: a trait with several impls. The program prints what
each entity ended up with:

```text
{{#include ../../code/output/ch10_world_and_bundles.txt}}
```

### Bundles

The trait is `Bundle`, and `mini-bevy` implements it in exactly two ways:

```rust
{{#include ../../code/crates/mini-bevy/src/world.rs:bundle}}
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
{{#include ../../code/compile_fail/ch10_bundle_overlap.rs:impls}}
```

The compiler rejects it:

```text
{{#include ../../code/compile_fail/ch10_bundle_overlap.stderr}}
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
{{#include ../../code/compile_fail/ch10_not_a_component.rs:caller}}
```

```text
{{#include ../../code/compile_fail/ch10_not_a_component.stderr}}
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
{{#include ../../code/crates/mini-bevy/src/param.rs:system_param}}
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
{{#include ../../code/examples/ch10_param_protocol.rs:params}}
```

Phase one creates the state and the access set:

```rust
{{#include ../../code/examples/ch10_param_protocol.rs:phase_one}}
```

Already, before anything runs, the access set can answer questions. A system
that only reads `Time` could run alongside `tick`; one that writes `Time` could
not:

```rust
{{#include ../../code/examples/ch10_param_protocol.rs:compare}}
```

Phase two produces the items, three times:

```rust
{{#include ../../code/examples/ch10_param_protocol.rs:phase_two}}
```

Finally the program prints two types: the parameter type and its item type.

```rust
{{#include ../../code/examples/ch10_param_protocol.rs:types}}
```

Predict the output. Does `count` start again at 1 on every run? What do the two
type names look like?

```text
{{#include ../../code/output/ch10_param_protocol.txt}}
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

```rust,ignore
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
{{#include ../../code/crates/mini-bevy/src/param.rs:res}}
```

`Res<'w, T>` wraps a `Ref<'w, T>`, the guard of a `RefCell` borrow, and
dereferences to `T`. Its state is `()`: it needs nothing between runs. Its item
for a run is `Res<'w, T>` with that run's world lifetime. `init_access` registers
a read of `T` (after checking that the resource exists), and `get_param` borrows
the resource. `ResMut` is the same with `RefMut` and a write.

`Local` is the parameter with real state:

```rust
{{#include ../../code/crates/mini-bevy/src/param.rs:local}}
```

Its state is a `T`, created with `T::default()`, and its item borrows that
state: `Local<'s, T>` wraps `&'s mut T`. Notice which lifetime it uses. The value
lives in the parameter's state, which belongs to the system, not in the world;
so it borrows for `'s`. That is the reason the item type has two lifetimes at
all.

What does "belongs to the system" mean in practice? Here are two systems with
local state (`code/examples/ch10_local_state.rs`):

```rust
{{#include ../../code/examples/ch10_local_state.rs:counter}}
```

```rust
{{#include ../../code/examples/ch10_local_state.rs:history}}
```

The schedule contains `counter` twice:

```rust
{{#include ../../code/examples/ch10_local_state.rs:schedule}}
```

Before you run it: does the second `counter` continue the count of the first, or
does it have its own?

```text
{{#include ../../code/output/ch10_local_state.txt}}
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
{{#include ../../code/crates/mini-bevy/src/param.rs:param_tuple}}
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
{{#include ../../code/examples/ch10_custom_param.rs:messages}}
```

The reader borrows the resource for `'w` and a cursor for `'s`. The cursor is
the position up to which this system has read, and it must persist between runs
and differ from system to system: exactly what a parameter's state is for. The
impl delegates the rest to `Res`:

```rust
{{#include ../../code/examples/ch10_custom_param.rs:impl}}
```

`init_access` reads the resource, so it asks `Res<Messages<T>>` to register its
access. `get_param` asks `Res` for its item too, passing `&mut ()` as `Res`'s
(empty) state, and pairs it with the cursor. Three systems use it:

```rust
{{#include ../../code/examples/ch10_custom_param.rs:systems}}
```

`send` adds a ping every frame and a pong every second frame;
`print_every_other` reads only every other frame. Predict what each reader sees
in frames 1 to 3:

```text
{{#include ../../code/output/ch10_custom_param.txt}}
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
{{#include ../../code/crates/mini-bevy/src/query.rs:query_data}}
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
{{#include ../../code/crates/mini-bevy/src/query.rs:query_impls}}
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
{{#include ../../code/crates/mini-bevy/src/query.rs:query_tuple}}
```

It fetches every element, iterates over all of them in step, and keeps an entity
only when every element produced an item. The empty tuple, `()`, matches every
entity. Finally, `Query` itself is a system parameter that holds the fetch:

```rust
{{#include ../../code/crates/mini-bevy/src/query.rs:query}}
```

Here are four systems with four queries (`code/examples/ch10_queries.rs`):

```rust
{{#include ../../code/examples/ch10_queries.rs:systems}}
```

and the world they run on:

```rust
{{#include ../../code/examples/ch10_queries.rs:world}}
```

Before you run it, decide which entities each system visits. Which ones have a
`Name`? Which have both a position and a velocity? What does `everyone` print
for the rock? How many entities match `()`?

```text
{{#include ../../code/output/ch10_queries.txt}}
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
{{#include ../../code/compile_fail/ch10_not_query_data.rs:system}}
```

The compiler reports the error twice, once for the type in the signature and once
for the binding of the argument; here is the first:

```text
{{#include ../../code/compile_fail/ch10_not_query_data.stderr:1:26}}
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
{{#include ../../code/compile_fail/ch10_static_on_trait.rs:trait}}
```

```rust
{{#include ../../code/compile_fail/ch10_static_on_trait.rs:system}}
```

The function is rejected on its own, without being used anywhere:

```text
{{#include ../../code/compile_fail/ch10_static_on_trait.stderr}}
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
{{#include ../../code/crates/mini-bevy/src/access.rs:access}}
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
{{#include ../../code/examples/ch10_access_conflicts.rs:systems}}
```

A helper runs each one and catches the panic, to print its message:

```rust
{{#include ../../code/examples/ch10_access_conflicts.rs:try_run}}
```

```rust
{{#include ../../code/examples/ch10_access_conflicts.rs:runs}}
```

Which of the four will run? And for the ones that panic, will the panic come
from initialization or from the `RefCell` when the run borrows the data?

```text
{{#include ../../code/output/ch10_access_conflicts.txt}}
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
