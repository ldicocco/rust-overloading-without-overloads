# Chapter 11 · Inside Bevy II: From Functions to Schedules

Chapter 10 ended with a world full of data and a set of parameters that know how
to hand pieces of it to a system. This chapter is about the systems themselves.
Here is the line from the simulation that started it all:

```rust
app.add_systems((movement, report, speed_up));
```

`add_systems` is one method. It accepted a tuple of three functions whose
signatures have nothing in common: a query and a resource; a query and a mutable
resource; a single mutable resource. It would also have accepted one function, a
tuple of tuples, a function that takes `&mut World`, a chain of functions that
pass values to each other, and a group of functions guarded by a condition.
Behind that one method is a stack of traits, each overloaded with the technique
of Chapter 7, each with its own tag. The tags are inferred, never written, and
they are the best place to start: we can make the compiler show them to us.

**In this chapter you will learn:**
- what tags the compiler infers when a function becomes a system, and how to
  read them
- why Bevy's tag for a function is a function-pointer type `fn(P1, .., Pn) -> Out`
- the double higher-ranked bound of `SystemParamFunction`: what each half does,
  and what breaks without it (with the two failing programs)
- the curious `call_inner` helper, and what experiments say about it
- systems with input (`In<T>`), the `HasSystemInput` tag, and `pipe`
- `System`, `FunctionSystem` and the three impls of `IntoSystem`, including
  exclusive systems and how Bevy 0.20 removed one of them
- `IntoScheduleConfigs` for single systems, tuples and conditions, and how a
  schedule turns access sets into batches
- how these traits changed from Bevy 0.14 to 0.20

## Printing the markers

A helper function with a type parameter `M` and a bound that mentions it makes
the compiler solve for `M`, and `type_name` prints the answer
(`code/examples/ch11_inferred_markers.rs`; `mini-bevy`'s `short_type_name` calls
it and drops the module paths). The format of `type_name` is meant for people
and is not guaranteed to stay the same across Rust versions. Two such helpers,
one for each of the traits this chapter is about:

```rust
/// The marker of the `IntoSystem` impl the compiler picks for `system`.
fn system_marker<In, Out, M, S: IntoSystem<In, Out, M>>(_system: &S) -> String {
    short_type_name::<M>()
}

/// The marker of the `IntoScheduleConfigs` impl the compiler picks.
fn configs_marker<M, S: IntoScheduleConfigs<M>>(_systems: &S) -> String {
    short_type_name::<M>()
}
```

The program asks for the markers of five functions and a closure:

```rust
println!("tick:   {}", system_marker(&tick));
println!("award:  {}", system_marker(&award));
println!("count:  {}", system_marker(&count));
println!("double: {}", system_marker(&double));
println!("setup:  {}", system_marker(&setup));
let closure = |time: Res<Time>| time.0 > 1.0;
println!("closure: {}", system_marker(&closure));
```

`tick` takes `ResMut<Time>`; `award` takes `ResMut<Score>` and `Res<Time>`;
`count` takes a `Local<u32>` and returns `u32`; `double` takes an `In<u32>` and
returns `u32`; `setup` takes `&mut World`. Then two tuples:

```rust
println!(
    "(tick, award):\n{}",
    pretty(&configs_marker(&(tick, award)), 1)
);
let nested = configs_marker(&(tick, (award, setup)));
println!("(tick, (award, setup)):\n{}", pretty(&nested, 1));
```

(The program lays long tuple types out over several lines for reading; the
helper that does it is at the bottom of the file and plays no other role.)

```text
tick:   (IsFunctionSystem, fn(ResMut<'_, Time>))
award:  (IsFunctionSystem, fn(ResMut<'_, Score>, Res<'_, Time>))
count:  (IsFunctionSystem, fn(Local<'_, u32>) -> u32)
double: (IsFunctionSystem, (HasSystemInput, fn(In<u32>) -> u32))
setup:  (IsExclusiveFunctionSystem, fn(&'_ mut World))
closure: (IsFunctionSystem, fn(Res<'_, Time>) -> bool)
(tick, award):
    (
        ScheduleConfigTupleMarker,
        (IsFunctionSystem, fn(ResMut<'_, Time>)),
        (IsFunctionSystem, fn(ResMut<'_, Score>, Res<'_, Time>)),
    )
(tick, (award, setup)):
    (
        ScheduleConfigTupleMarker,
        (IsFunctionSystem, fn(ResMut<'_, Time>)),
        (
            ScheduleConfigTupleMarker,
            (IsFunctionSystem, fn(ResMut<'_, Score>, Res<'_, Time>)),
            (IsExclusiveFunctionSystem, fn(&'_ mut World)),
        ),
    )
```

Every line is a small proof, written by the compiler, of *how* each value
satisfies the trait. Read `award`'s from the inside out. The inner part,
`fn(ResMut<'_, Score>, Res<'_, Time>)`, is a function-pointer type made of
`award`'s parameter types: it is the marker of the impl of
`SystemParamFunction` that `award` uses. The outer pair says that the
`IntoSystem` impl used was the one for function systems, `IsFunctionSystem`,
wrapping that inner marker. `double` has one more layer, `HasSystemInput`,
because its first argument is an input rather than a parameter. `setup` went
through a different impl altogether, `IsExclusiveFunctionSystem`. The closure is
treated exactly like a function. And a tuple of systems has a marker that is the
tuple of its elements' markers, after a `ScheduleConfigTupleMarker`; a nested
tuple nests.

The rest of the chapter goes through these layers from the inside out: the
function marker, the bound behind it, inputs, the step from function to system,
and finally schedules.

## The marker is a function-pointer type

Here is the impl that turns a function of system parameters into a
`SystemParamFunction`, as `mini-bevy` generates it for every arity from 0 to 12
(`code/crates/mini-bevy/src/system.rs`):

```rust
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
```

Most of it should look familiar from Chapter 7. The impl is a blanket impl over
`Func`, one per arity. `type Param = ($($P,)*)`: all the arguments together are
one system parameter, their tuple, which is why Chapter 10 needed tuples of
parameters to be parameters. `run` receives the item of that tuple for one run,
destructures it, and calls the function.

The new element is the tag. In axum it is a tuple, `(M, T1, .., Tn)`; here it is
`fn($($P,)*) -> Out`, the type of a function pointer with the same parameter
types and output as the function. No such function pointer is ever created. The
type is used as a container for the list of types `P1, .., Pn, Out`, and it does
the job a tag must do (Chapter 6): two impls for different arities have tags
`fn(P0) -> Out` and `fn(P0, P1) -> Out`, which cannot be the same type, so the
impls cannot overlap. As a bonus, the tag reads like the signature it was taken
from.

In Bevy the same impl is in bevy_ecs 0.20.1, `src/system/function_system.rs`,
generated by `all_tuples!(impl_system_function, 0, 16, F)`, with the tag
`fn($($param,)*) -> Out` and the same `call_inner` helper. The trait carries a
`#[diagnostic::on_unimplemented]` attribute with the message
"`{Self}` is not a valid system", which `mini-bevy` copies.

## The double bound

The `where` clause of that impl is the most unusual thing in this chapter:

```rust
for<'a> &'a mut Func:
    FnMut($($P),*) -> Out +
    FnMut($(SystemParamItem<$P>),*) -> Out,
```

Two bounds on the same type, saying that the function can be called with two
lists of arguments. To see why both are needed, look at what the user writes and
at what `run` has.

The user writes `fn award(mut score: ResMut<Score>, time: Res<Time>)`. Both
types have elided lifetimes, so `award` is really generic over two lifetimes:
for any `'a` and `'b`, it accepts a `ResMut<'a, Score>` and a `Res<'b, Time>`.
The compiler writes its type as `for<'a, 'b> fn(ResMut<'a, Score>, Res<'b,
Time>) {award}`, and you will meet exactly that in a diagnostic below. Read
`for<'a, 'b>` as "for all lifetimes `'a` and `'b`": a *higher-ranked* type.

`run`, on the other hand, has `SystemParamItem<'_, '_, (P0, P1)>`: the items of
this run, with this run's lifetimes. It must call `award` with those.

So the bound has two jobs. It must let the compiler find `P0` and `P1` from
`award`'s signature, since nobody writes them. And it must promise that `award`
accepts the items, whatever lifetimes a run produces. To try each half on its
own, we copy the mechanism into a trait of our own, with one impl for two
parameters (`code/examples/ch11_double_bound.rs`):

```rust
pub trait ParamFunction<Marker> {
    type Param: SystemParam;
    fn run(&mut self, param: SystemParamItem<'_, '_, Self::Param>);
}

impl<Func, P0: SystemParam, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
where
    for<'a> &'a mut Func:
        FnMut(P0, P1) + FnMut(SystemParamItem<P0>, SystemParamItem<P1>),
{
    type Param = (P0, P1);
    fn run(&mut self, param: SystemParamItem<'_, '_, (P0, P1)>) {
        fn call_inner<A, B>(mut f: impl FnMut(A, B), a: A, b: B) {
            f(a, b)
        }
        let (p0, p1) = param;
        call_inner(self, p0, p1)
    }
}
```

One detail before running it. The second bound mentions `SystemParamItem<P0>`
with its two lifetimes elided. Inside the parentheses of `FnMut(..)`, elided
lifetimes follow the rules of function signatures: each becomes a lifetime of
its own that the bound quantifies over, as if the bound began with a `for<..>`
naming them all. So the second bound says "callable with the items of `P0` and
`P1`, *whatever* their lifetimes".

A helper prints what the compiler inferred for `Param` and runs the function
once, by hand:

```rust
/// What the compiler inferred for `Param`, and one run by hand.
fn run_once<M, F: ParamFunction<M>>(mut f: F, world: &mut World) {
    println!("Param = {}", short_type_name::<F::Param>());
    let mut state = <F::Param as SystemParam>::init_state(world);
    let items = <F::Param as SystemParam>::get_param(&mut state, world);
    f.run(items);
}
```

```rust
run_once(award, &mut world);
run_once(
    |time: Res<Time>, mut score: ResMut<Score>| score.0 += time.0 as u32,
    &mut world,
);
println!("score = {}", world.resource::<Score>().0);
```

This version compiles and runs:

```text
Param = (ResMut<'_, Score>, Res<'_, Time>)
Param = (Res<'_, Time>, ResMut<'_, Score>)
score = 16
```

The compiler recovered `(ResMut<Score>, Res<Time>)` from `award` and
`(Res<Time>, ResMut<Score>)` from the closure, whose arguments come in the other
order. Now take the bound apart.

### Only the first bound

Keep only the bound that mentions `P0` and `P1` themselves
(`code/compile_fail/ch11_only_inference_bound.rs`):

```rust
impl<Func, P0: SystemParam, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
where
    for<'a> &'a mut Func: FnMut(P0, P1),
{
    type Param = (P0, P1);
    fn run(&mut self, param: SystemParamItem<'_, '_, (P0, P1)>) {
        fn call_inner<A, B>(mut f: impl FnMut(A, B), a: A, b: B) {
            f(a, b)
        }
        let (p0, p1) = param;
        call_inner(self, p0, p1)
    }
}
```

Before you look: will the impl itself compile, or only fail when used?

```text
error[E0308]: arguments to this function are incorrect
  --> compile_fail/ch11_only_inference_bound.rs:23:9
   |
13 | impl<Func, P0: SystemParam, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
   |            --               -- expected this type parameter
   |            |
   |            expected this type parameter
...
23 |         call_inner(self, p0, p1)
   |         ^^^^^^^^^^
   |
note: expected type parameter `P0`, found associated type
  --> compile_fail/ch11_only_inference_bound.rs:23:26
   |
23 |         call_inner(self, p0, p1)
   |                          ^^
   = note: expected type parameter `P0`
             found associated type `<P0 as SystemParam>::Item<'_, '_>`
note: expected type parameter `P1`, found associated type
  --> compile_fail/ch11_only_inference_bound.rs:23:30
   |
23 |         call_inner(self, p0, p1)
   |                              ^^
   = note: expected type parameter `P1`
             found associated type `<P1 as SystemParam>::Item<'_, '_>`
note: function defined here
  --> compile_fail/ch11_only_inference_bound.rs:19:12
   |
19 |         fn call_inner<A, B>(mut f: impl FnMut(A, B), a: A, b: B) {
   |            ^^^^^^^^^^                                ----  ----
help: consider further restricting this bound
   |
13 | impl<Func, P0: SystemParam<Item<'_, '_> = P0>, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
   |                           +++++++++++++++++++
help: consider further restricting this bound
   |
13 | impl<Func, P0: SystemParam, P1: SystemParam<Item<'_, '_> = P1>> ParamFunction<fn(P0, P1)> for Func
   |                                            +++++++++++++++++++
```

The impl itself fails, inside `run`. "arguments to this function are incorrect"
points at the call to `call_inner`; the labels at the top mark `P0` and `P1` as
the types the call expected; the notes say what it got instead: "expected type
parameter `P0`, found associated type `<P0 as SystemParam>::Item<'_, '_>`". With
only this bound, the function is known to accept a `P0`, but `run` has a
`P0::Item` for this run, and those are different types as far as the compiler
can tell.

The two `help`s at the end deserve a moment, because they are wrong in an
instructive way. The first suggests requiring
`P0: SystemParam<Item<'_, '_> = P0>` (the second, the same for `P1`): that the
item be *equal* to the parameter type. For `Res<Time>`, whose item for a run is
`Res<'w, Time>`, that would say `Res<'w, Time>` is the same type as `Res<'?,
Time>` for every `'w`, which no single type can satisfy. The relation we need is
"the same type with other lifetimes", and Rust has no way to state it. That is
why the second bound exists.

### Only the second bound

Now keep only the bound that mentions the items
(`code/compile_fail/ch11_only_semantic_bound.rs`):

```rust
impl<Func, P0: SystemParam, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
where
    for<'a> &'a mut Func: FnMut(SystemParamItem<P0>, SystemParamItem<P1>),
{
    type Param = (P0, P1);
    fn run(&mut self, param: SystemParamItem<'_, '_, (P0, P1)>) {
        fn call_inner<A, B>(mut f: impl FnMut(A, B), a: A, b: B) {
            f(a, b)
        }
        let (p0, p1) = param;
        call_inner(self, p0, p1)
    }
}
```

This impl compiles: `run` passes items to a function that accepts items. The
failure comes when you try to use it:

```rust
pub fn takes<M, F: ParamFunction<M>>(_f: F) {}

pub struct Score(pub u32);
pub struct Time(pub f32);
fn award(_score: ResMut<Score>, _time: Res<Time>) {}

pub fn caller() {
    takes(award);
}
```

The diagnostic is long; here is its first half, which carries the whole story
(the rest repeats it for the second argument):

```text
error[E0283]: type annotations needed
  --> compile_fail/ch11_only_semantic_bound.rs:36:5
   |
36 |     takes(award);
   |     ^^^^^ ----- type must be known at this point
   |     |
   |     cannot infer type of the type parameter `M` declared on the function `takes`
   |
   = note: the type must implement `SystemParam`
   = help: the following types implement trait `SystemParam`:
             ()
             (P0,)
             (P0, P1)
             (P0, P1, P2)
             (P0, P1, P2, P3)
             (P0, P1, P2, P3, P4)
             (P0, P1, P2, P3, P4, P5)
             (P0, P1, P2, P3, P4, P5, P6)
           and 9 others
   = note: cannot satisfy `for<'a, 'b> <_ as SystemParam>::Item<'a, 'b> == _`
note: required for `for<'a, 'b> fn(ResMut<'a, Score>, Res<'b, Time>) {award}` to implement `ParamFunction<fn(_, _)>`
  --> compile_fail/ch11_only_semantic_bound.rs:13:46
   |
13 | impl<Func, P0: SystemParam, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
   |                -----------                   ^^^^^^^^^^^^^^^^^^^^^^^^^     ^^^^
   |                |
   |                unsatisfied trait bound introduced here
note: required by a bound in `takes`
  --> compile_fail/ch11_only_semantic_bound.rs:29:20
   |
29 | pub fn takes<M, F: ParamFunction<M>>(_f: F) {}
   |                    ^^^^^^^^^^^^^^^^ required by this bound in `takes`
```

"type annotations needed" and "cannot infer type of the type parameter `M`": the
compiler could not find the tag `fn(P0, P1)`. The line that explains why is
"cannot satisfy `for<'a, 'b> <_ as SystemParam>::Item<'a, 'b> == _`". The
compiler knows what `award` accepts: a `ResMut<'a, Score>` for any `'a`. It is
looking for a type `_` (that would be `P0`) whose item is that. But an
associated type is a function from a type to a type, and it can only be
computed forwards. Going backwards, from an item to the parameter that produced
it, would need the function to be one-to-one, and nothing guarantees that: a
crate could define its own parameter whose item is also `ResMut<'w, Score>`.
With several possible answers and no rule to pick one, inference gives up. The
note "required for `for<'a, 'b> fn(ResMut<'a, Score>, Res<'b, Time>) {award}`"
shows the higher-ranked type of `award` that this section started from. The
diagnostic ends with a suggestion:

```text
help: consider specifying the generic arguments
   |
36 |     takes::<fn(P0, P1), _>(award);
   |          +++++++++++++++++
```

Writing the tag by hand is exactly what the pattern exists to avoid.

### Both

So the two halves have two different jobs:

- **`FnMut(P0, P1)` is the inference handle.** It mentions the parameter types
  directly, so unifying it with the function's signature determines `P0` and
  `P1`. This is the "compiler can see a function's parameter types" thread of
  Chapter 5, with one twist: it only works through a bound that names those
  types plainly.
- **`FnMut(SystemParamItem<P0>, SystemParamItem<P1>)` is the semantic
  obligation.** It promises that the function accepts what `run` will actually
  pass, whatever lifetimes a run produces.

A plain function satisfies both because it is generic over its lifetimes: one of
its instances is the parameter type with whatever lifetimes inference chose,
another is the item type for any run. The original study this book grew out of
reported the same two failures with rustc 1.75; they reproduce unchanged with
rustc 1.100.0.

## Two curiosities: `call_inner` and `&'a mut Func`

Every impl in this chapter so far calls the function through a strange helper.
Bevy's source explains it in a comment (bevy_ecs 0.20.1,
`src/system/function_system.rs`; the same comment is in 0.14.2):

```rust
// Yes, this is strange, but `rustc` fails to compile this impl
// without using this function. It fails to recognize that `func`
// is a function, potentially because of the multiple impls of `FnMut`
```

The comment in `mini-bevy`'s impl, shown earlier, gives a different reason; this
section shows where it comes from. Here is the impl with the function called
directly (`code/compile_fail/ch11_direct_call.rs`):

```rust
impl<Func, P0: SystemParam, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
where
    for<'a> &'a mut Func:
        FnMut(P0, P1) + FnMut(SystemParamItem<P0>, SystemParamItem<P1>),
{
    type Param = (P0, P1);
    fn run(&mut self, param: SystemParamItem<'_, '_, (P0, P1)>) {
        let (p0, p1) = param;
        self(p0, p1)
    }
}
```

```text
error[E0618]: expected function, found `&mut Func`
  --> compile_fail/ch11_direct_call.rs:20:9
   |
18 |     fn run(&mut self, param: SystemParamItem<'_, '_, (P0, P1)>) {
   |            --------- `self` has type `&mut Func`
19 |         let (p0, p1) = param;
20 |         self(p0, p1)
   |         ^^^^--------
   |         |
   |         call expression requires function
```

E0618, "expected function, found `&mut Func`". The label is honest: `self` has
type `&mut Func`, and the compiler does not use the `where` clause about
`&'a mut Func` to treat it as callable. Passing `self` to a function whose
parameter is `impl FnMut(A, B)` turns the question around: the compiler checks
that `&mut Func` satisfies `FnMut(A, B)`, which the `where` clause proves, and
inside the helper `f` is an ordinary callable value.

Is it really "the multiple impls of `FnMut`"? An experiment says the form of the
bound matters more. Here are the same two bounds written on `Func` itself
instead of on `&'a mut Func` (`code/examples/ch11_bound_on_func.rs`):

```rust
impl<Func, P0: SystemParam, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
where
    Func: FnMut(P0, P1) + FnMut(SystemParamItem<P0>, SystemParamItem<P1>),
{
    type Param = (P0, P1);
    fn run(&mut self, param: SystemParamItem<'_, '_, (P0, P1)>) {
        let (p0, p1) = param;
        self(p0, p1) // no helper needed
    }
}
```

This version compiles, with the direct call, and accepts both a function and a
capturing closure:

```text
score = 16
```

Both bounds are there, so two `FnMut` impls are in play, and the direct call
works. (Exercise 3 asks the opposite question: does the direct call work with a
single bound written on `&'a mut Func`?) Why Bevy writes its bound on
`&'a mut Func`, the source does not say. That form states exactly what `run`
does, calling the function through `&mut self`; for functions and closures the
standard library's `impl<F: FnMut> FnMut for &mut F` makes the two forms accept
the same values in every case we tried. `mini-bevy` keeps Bevy's form, and its
helper, so that its code reads like Bevy's.

## Systems with input: `In<T>`, `HasSystemInput` and `pipe`

A system can take one value that is not a system parameter: an *input*, passed
by whoever runs the system. It must be the first argument, wrapped in `In<T>`.
Here is the second impl that `mini-bevy` generates for every arity:

```rust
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
```

It is the first impl with `In<Input>` in front of the parameters, in the
function bound, in the item bound and in the call. `type In = Input` records the
input type, so that a pipe can check that one system's output fits the next
one's input.

Look at its tag: `(HasSystemInput, fn(In<Input>, $($P,)*) -> Out)`. Why not
simply `fn(In<Input>, $($P,)*) -> Out`, in the same style as the first impl?
Because then the two impls would have tags of the same shape, and
`fn(P0, P1) -> Out` unifies with `fn(In<Input>, P1) -> Out` when
`P0 = In<Input>`. Bevy 0.14 used exactly that tag (in bevy_ecs 0.14.2,
`SystemParamFunction<fn(In<Input>, $($param,)*) -> Out>`). The impls were still
accepted, because the first one requires `P0: SystemParam` and `In<Input>` is
not a system parameter, a fact the compiler can rely on since both the trait and
the type belong to the crate: the crate-local negative reasoning of Chapter 6.
Since 0.15 the tag has been `(HasSystemInput, fn(In, ...) -> Out)`, a tuple that
can never equal a function-pointer type, so the impls are disjoint on their face.
It is a real-world instance of a rule from Chapter 6: when disjointness rests on
reasoning, a marker type makes it syntactic.

Inputs make pipes possible. `pipe` builds a system that runs one system and
passes its output to the next (`code/crates/mini-bevy/src/system.rs`):

```rust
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
```

`B: System<In = A::Out>` is the check that the pieces fit. Here are three
systems that fit together (`code/examples/ch11_input_and_pipe.rs`):

```rust
/// No input; returns a value.
fn parse(settings: Res<Settings>) -> Result<u32, String> {
    settings
        .raw
        .parse()
        .map_err(|_| format!("not a number: {:?}", settings.raw))
}

/// Takes the output of `parse` as its input.
fn check(In(result): In<Result<u32, String>>, mut log: ResMut<Log>) -> u32 {
    match result {
        Ok(n) => n,
        Err(message) => {
            log.0.push(message);
            0
        }
    }
}

fn record(In(n): In<u32>, mut log: ResMut<Log>) {
    log.0.push(format!("value = {n}"));
}
```

The schedule runs the pipe twice, changing the setting in between:

```rust
let mut schedule = Schedule::new();
schedule.add_systems(parse.pipe(check).pipe(record));
println!("system: {}", schedule.system_names()[0]);
schedule.run(&mut world);
world.resource_mut::<Settings>().raw = "forty-two";
schedule.run(&mut world);
```

and the world runs a pipe once, ending in a closure:

```rust
let doubled = world.run_system_once(
    parse.pipe(|In(r): In<Result<u32, String>>| r.map_or(-1, |n| 2 * i64::from(n))),
);
println!("run once: {doubled}");
```

The second run parses `"forty-two"`. Predict the log, and the value of
`doubled`:

```text
system: parse -> check -> record
run once: -1
log: value = 42
log: not a number: "forty-two"
log: value = 0
```

The first run records 42. The second fails to parse; `check` logs the error and
passes 0 on; `record` records it. The pipe run once sees the same failing
setting, so the closure maps the error to -1. The pipe itself is one system,
named after its parts, with the accesses of both. Bevy's `pipe` is a provided
method of `IntoSystem` (bevy_ecs 0.20.1, `src/system/mod.rs`) that returns an
`IntoPipeSystem`.

## From function to `System`

A schedule stores systems of unrelated types side by side, so it needs a trait
it can box:

```rust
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
```

`System` has no type parameters and no generic methods, so `Box<dyn System<In =
(), Out = ()>>` is a valid type: this is where the erasure happens. A function
becomes a `FunctionSystem`:

```rust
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
```

`initialize` runs the first phase of the parameter protocol of Chapter 10 for
the tuple of all the parameters: it creates the state and records the accesses.
`run` runs the second phase and calls the function. The struct keeps the
function, its name, the state and the access set, and one more field:
`_marker: PhantomData<fn() -> Marker>`. The tag `Marker` must be a parameter of
the struct, because the `System` impl uses it (an impl may only use type
parameters that appear in the type or the trait, Chapter 6), but no value of
type `Marker` exists. `PhantomData<fn() -> Marker>` is the choice of Chapter 6:
the struct owns no `Marker`, and `fn() -> Marker` is `Send`, `Sync` and covariant
whatever `Marker` is. Bevy's `FunctionSystem` (bevy_ecs 0.20.1,
`src/system/function_system.rs`) has the field
`marker: PhantomData<fn(In) -> (Marker, Out)>`, with the comment
"`PhantomData<fn()-> T>` gives this safe Send/Sync impls".

![From a plain function to a scheduled system. Inference finds the marker and the parameter types; `into_system` builds a `FunctionSystem`, which the schedule stores boxed, as a `dyn System`; initialization records its accesses, from which the schedule computes batches.](../images/ch11-function-to-schedule.svg)

## `IntoSystem` and its tags

What `add_systems` and `pipe` accept is anything that can *become* a system:

```rust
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
```

Three blanket impls of one trait. One is for every `F: SystemParamFunction`,
another for every `F: ExclusiveSystemParamFunction`, the last for every
`S: System`. Without the tags, these would be three blanket impls with the same
head, `IntoSystem<..> for F`, and Chapter 6 told you how that ends. With the
tags `(IsFunctionSystem, Marker)`, `(IsExclusiveFunctionSystem, Marker)` and
`()`, the heads cannot unify. The inner `Marker` is the marker of the
`SystemParamFunction` impl, so the tag of `IntoSystem` records the whole
derivation, as the printed markers at the start of the chapter showed.

The identity impl, with tag `()`, is easy to forget and easy to see
(`code/examples/ch11_into_system_tags.rs`):

```rust
println!("bump:  {}", tag_of(&bump));
println!("reset: {}", tag_of(&reset));

// A value that is already a system goes through the identity impl.
let mut built = IntoSystem::into_system(bump);
println!("built: {}", tag_of(&built));
println!("built has type {}", type_of(&built));
```

```text
bump:  (IsFunctionSystem, fn(ResMut<'_, Counter>))
reset: (IsExclusiveFunctionSystem, fn(&'_ mut World))
built: ()
built has type FunctionSystem<fn(ResMut<'_, Counter>), bump>
counter = 1
```

`into_system` turned `bump` into a `FunctionSystem<fn(ResMut<'_, Counter>),
bump>`: its type parameters are the marker and the function's own type (a
function item's type prints as its name). Passing that value where a system is
expected uses the identity impl, tag `()`.

### Exclusive systems

The third family is for functions that take the whole world mutably:

```rust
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
```

An exclusive system registers no individual accesses; it marks its access set as
exclusive, and an exclusive access conflicts with every other system. Here is a
schedule with one in the middle (`code/examples/ch11_exclusive.rs`):

```rust
/// Exclusive: spawns entities and changes a resource, all through `&mut World`.
fn spawn_wave(world: &mut World) {
    let wave = world.resource::<Wave>().0;
    for i in 0..wave {
        world.spawn(Position(i));
    }
    world.resource_mut::<Wave>().0 += 1;
}

fn count(mut query: Query<&Position>, wave: Res<Wave>) {
    println!(
        "next wave {}: {} entities",
        wave.0,
        query.iter_mut().count()
    );
}

fn sum(mut query: Query<&Position>) {
    println!(
        "sum of positions: {}",
        query.iter_mut().map(|p| p.0).sum::<u32>()
    );
}
```

```rust
let mut schedule = Schedule::new();
schedule.add_systems((count, sum, spawn_wave, count, sum));
schedule.initialize(&mut world);
for (i, batch) in schedule.batches().iter().enumerate() {
    println!("batch {i}: {}", batch.join(" | "));
}
schedule.run(&mut world);
schedule.run(&mut world);
```

`count` and `sum` only read. Predict the batches: can the first `count` and
`sum` share one? Can anything share a batch with `spawn_wave`?

```text
batch 0: count | sum
batch 1: spawn_wave
batch 2: count | sum
next wave 1: 0 entities
sum of positions: 0
next wave 2: 1 entities
sum of positions: 0
next wave 2: 1 entities
sum of positions: 0
next wave 3: 3 entities
sum of positions: 1
```

Readers share a batch; the exclusive system gets one to itself. Within a run the
systems keep their order, so the second pair sees the entities that `spawn_wave`
just created.

This third family is where Bevy's history is most instructive. From 0.14 to
0.16, Bevy had an `IsExclusiveFunctionSystem` impl with the tag
`(IsExclusiveFunctionSystem, Marker)`; from 0.17 to 0.19 the tag was
`(IsExclusiveFunctionSystem, Marker, Out)`. Throughout, an exclusive function
could take extra *exclusive* parameters after `&mut World`, with the marker
`fn(P1, .., Pn) -> Out` for functions `FnMut(&mut World, P1, .., Pn) -> Out`
(checked in 0.14.2 and 0.19.1). In 0.20.0 the whole family is gone.
`&mut World` became an ordinary system parameter
(`unsafe impl SystemParam for &'_ mut World` in `src/system/system_param.rs`),
whose `init_access` requires exclusive access to the world. An exclusive system is
now a function system like any other, whose parameter happens to conflict with
everything. One special case became one more parameter, and a whole impl family,
with its tag, disappeared. `mini-bevy` keeps the older design, which has the
advantage of showing three tags at work.

## Many systems at once: `IntoScheduleConfigs`

`add_systems` accepts more than `IntoSystem` does: tuples, nested tuples, and
groups with conditions. Its bound is `IntoScheduleConfigs`
(`code/crates/mini-bevy/src/schedule.rs`):

```rust
/// Systems ready to be added to a schedule, with their run conditions.
#[derive(Default)]
pub struct ScheduleConfigs {
    /// Each system and the indices (into `conditions`) of the conditions that
    /// must all hold for it to run.
    systems: Vec<(BoxedSystem, Vec<usize>)>,
    conditions: Vec<BoxedCondition>,
}

impl ScheduleConfigs {
    /// Move the systems and conditions of `other` to the end of `self`,
    /// shifting its condition indices past the conditions already here.
    fn append(&mut self, other: ScheduleConfigs) {
        let offset = self.conditions.len();
        self.conditions.extend(other.conditions);
        self.systems
            .extend(other.systems.into_iter().map(|(system, conditions)| {
                (system, conditions.into_iter().map(|c| c + offset).collect())
            }));
    }
}

/// What `add_systems` accepts: a system, a tuple of things it accepts, or the
/// result of `run_if`.
pub trait IntoScheduleConfigs<Marker>: Sized {
    fn into_configs(self) -> ScheduleConfigs;

    /// Run these systems only when `condition` returns `true`.
    fn run_if<M>(self, condition: impl IntoSystem<(), bool, M>) -> ScheduleConfigs {
        let mut configs = self.into_configs();
        let index = configs.conditions.len();
        configs
            .conditions
            .push(Box::new(IntoSystem::into_system(condition)));
        for (_, conditions) in &mut configs.systems {
            conditions.push(index);
        }
        configs
    }
}

/// Already converted.
impl IntoScheduleConfigs<()> for ScheduleConfigs {
    fn into_configs(self) -> ScheduleConfigs {
        self
    }
}

/// One system. Its marker is the marker of its `IntoSystem` impl.
impl<F, Marker> IntoScheduleConfigs<Marker> for F
where
    F: IntoSystem<(), (), Marker>,
{
    fn into_configs(self) -> ScheduleConfigs {
        let system: BoxedSystem = Box::new(IntoSystem::into_system(self));
        ScheduleConfigs {
            systems: vec![(system, Vec::new())],
            ..ScheduleConfigs::default()
        }
    }
}

/// Tag for tuples.
#[derive(Debug, Clone, Copy)]
pub struct ScheduleConfigTupleMarker;

/// A tuple: its marker is the tuple of the markers of its elements, so tuples
/// can nest: `(a, (b, c).run_if(cond), d)`.
macro_rules! impl_system_collection {
    ($(($P:ident, $S:ident)),*) => {
        #[allow(non_snake_case)]
        impl<$($P, $S: IntoScheduleConfigs<$P>),*>
            IntoScheduleConfigs<(ScheduleConfigTupleMarker, $($P,)*)> for ($($S,)*)
        {
            fn into_configs(self) -> ScheduleConfigs {
                let ($($S,)*) = self;
                let mut all = ScheduleConfigs::default();
                $( all.append($S.into_configs()); )*
                all
            }
        }
    };
}
overload_macros::all_tuples!(impl_system_collection, 1, 12, P, S);
```

A `ScheduleConfigs` holds boxed systems, boxed conditions and, for each system,
the indices of the conditions it must pass. Its `append` helper moves the
contents of one value to the end of another, shifting the moved indices past the
conditions already there; the tuple impls use it to put their elements together,
in order. The trait has three families of impls again:

- **Already converted**, tag `()`: a `ScheduleConfigs` value, which is what
  `run_if` returns.
- **One system**: anything that implements `IntoSystem<(), (), Marker>`, with
  the tag `Marker`, the same tag as its `IntoSystem` impl. The tag is passed
  through unchanged.
- **Tuples**: a tuple whose elements implement `IntoScheduleConfigs` with tags
  `P0, .., Pn` has the tag `(ScheduleConfigTupleMarker, P0, .., Pn)`. The tag of
  a tuple is the tuple of the tags of its elements: a *compositional* tag. That
  is what lets tuples nest, as the printed marker of `(tick, (award, setup))`
  showed.

The first two impls deserve a second look. The second is generic over its tag,
`Marker`; the first uses the tag `()`. For `Marker = ()` they would both apply to
a value that is a `ScheduleConfigs` *and* implements `IntoSystem<(), (), ()>`.
The compiler accepts them because it can tell that no such value exists:
`IntoSystem<.., ()>` is only implemented for types that implement `System`, and
`ScheduleConfigs` does not; both the type and the trait belong to the crate, so
no one else can change that. Bevy 0.20 does the same (`src/schedule/config.rs`):
`IntoScheduleConfigs<T, ()>` for `ScheduleConfigs<T>`,
`IntoScheduleConfigs<ScheduleSystem, ()>` for `BoxedSystem<(), ()>`, and
`IntoScheduleConfigs<ScheduleSystem, Marker>` for every
`F: IntoSystem<(), (), Marker>`.

### Conditions are systems too

`run_if` takes a condition, and a condition is anything that implements
`IntoSystem<(), bool, M>`: a system that returns `bool`. Overloading again, on
the same machinery. Here are four systems and two conditions
(`code/examples/ch11_configs_and_conditions.rs`):

```rust
fn next_frame(mut frame: ResMut<Frame>) {
    frame.0 += 1;
}
fn physics(frame: Res<Frame>, mut log: ResMut<Log>) {
    log.0.push(format!("frame {}: physics", frame.0));
}
fn animation(frame: Res<Frame>, mut log: ResMut<Log>) {
    log.0.push(format!("frame {}: animation", frame.0));
}
fn autosave(frame: Res<Frame>, mut log: ResMut<Log>) {
    log.0.push(format!("frame {}: autosave", frame.0));
}
```

```rust
/// A condition with a parameter.
fn not_paused(paused: Res<Paused>) -> bool {
    !paused.0
}

/// Another condition: a system with a different signature.
fn every_third_frame(frame: Res<Frame>) -> bool {
    frame.0.is_multiple_of(3)
}
```

The schedule mixes a single system, a tuple with a condition, and a single
system with a condition:

```rust
let mut schedule = Schedule::new();
schedule.add_systems((
    next_frame,
    (physics, animation).run_if(not_paused),
    autosave.run_if(every_third_frame),
));
```

and runs four frames, pausing in the second:

```rust
for frame in 1..=4 {
    world.resource_mut::<Paused>().0 = frame == 2;
    schedule.run(&mut world);
}
```

Which frames have physics and animation? Which have an autosave?

```text
frame 1: physics
frame 1: animation
frame 3: physics
frame 3: animation
frame 3: autosave
frame 4: physics
frame 4: animation
```

Frame 2 is paused, so the pair is skipped; frame 3 is the only multiple of 3, so
it has the only autosave. The condition on the tuple applies to both of its
systems. Bevy's `run_if` takes `impl SystemCondition<M>`, a trait implemented
for every `F: IntoSystem<In, bool, Marker, System: ReadOnlySystem>`
(`src/schedule/condition.rs`): a condition must also be a *read-only* system,
which `mini-bevy` does not check.

## Schedules: batches and conflicts

The schedule keeps one `ScheduleConfigs`, and `add_systems` appends each new
group to it. `initialize` initializes every system added since the last call,
which is where the conflicts of Chapter 10 panic, and `run` runs the systems in
order, skipping those whose conditions are false. The interesting part is what
the schedule can compute *without running anything*: which systems could run at
the same time.

`Schedule::batches` (in `code/crates/mini-bevy/src/schedule.rs`) walks the
systems in order and keeps a list of batches. Each system joins the last batch
if its access set is compatible with the access set of every system already in
it, and starts a new batch otherwise. Two access sets are compatible when
neither writes what the other reads or writes. Because a system only ever joins
the *last* batch, the batches respect the order in which systems were added: all
systems in a batch could run at the same time, and the batches run one after the
other. `Schedule::conflicts` lists every pair of systems whose accesses are not
compatible, with the data they conflict on.

Here are six systems of the simulation (`code/examples/ch11_batches.rs`):

```rust
fn tick(mut time: ResMut<Time>) {
    time.0 += 0.5;
}
fn movement(mut query: Query<(&mut Position, &Velocity)>, time: Res<Time>) {
    for (p, v) in &mut query {
        p.0 += v.0 * time.0;
    }
}
fn award(mut score: ResMut<Score>, time: Res<Time>) {
    score.0 += time.0 as u32;
}
fn steer(mut query: Query<&mut Velocity>) {
    for v in &mut query {
        v.0 *= 0.9;
    }
}
fn show_score(score: Res<Score>) {
    let _ = score.0;
}
fn show_positions(mut query: Query<&Position>) {
    let _ = query.iter_mut().count();
}
```

```rust
let mut schedule = Schedule::new();
schedule.add_systems((tick, movement, award, steer, show_score, show_positions));
schedule.initialize(&mut world);

for (i, batch) in schedule.batches().iter().enumerate() {
    println!("batch {i}: {}", batch.join(" | "));
}
for (a, b, data) in schedule.conflicts() {
    println!("{a} and {b} conflict on {}", data.join(", "));
}
```

Work out the batches before you run it. Write down, for each system, what it
reads and what it writes; then go down the list.

```text
batch 0: tick
batch 1: movement | award
batch 2: steer | show_score | show_positions
tick and movement conflict on Time
tick and award conflict on Time
movement and steer conflict on Velocity
movement and show_positions conflict on Position
award and show_score conflict on Score
```

`tick` writes `Time`, which `movement` reads, so `movement` starts a new batch.
`award` writes `Score` and reads `Time`, nothing `movement` touches, so it joins
it. `steer` writes `Velocity`, which `movement` reads: new batch. `show_score`
and `show_positions` only read data that `steer` does not touch, so all three
share the last batch. The conflict list is the same information, pair by pair:
it is what the scheduler would need to know to reorder systems safely.

Everything here was decided from the *types* of the functions. The scheduler
never looked inside `movement`; it read `Query<(&mut Position, &Velocity)>` and
`Res<Time>`. That is the deepest consequence of the pattern, and Chapter 17
returns to it: tuple dispatch lets a library see the types of a function's
inputs, and Bevy turns them into a declaration of what the function will touch.
Bevy's multi-threaded executor (`src/schedule/executor/multi_threaded.rs`) uses
the same access information to actually run compatible systems in parallel, and
its schedules can report *ambiguities* (the `ambiguity_detection` setting in
`src/schedule/schedule.rs`): pairs of conflicting systems whose relative order
the program never specified. In `mini-bevy`, the order of `add_systems` is
always the order of execution, so there are no ambiguities, only conflicts.

## What changed across Bevy versions

The mechanism of this chapter and the previous one has been stable for years;
the surface around it has not. The table lists the changes to the items
discussed in Chapters 10 and 11, each checked in the sources of bevy_ecs as
published on crates.io.

| bevy_ecs | Change |
|---|---|
| 0.14.2 | `init_state(world, system_meta)` registers accesses; input tag `fn(In<Input>, P..) -> Out`; `(IsExclusiveFunctionSystem, Marker)`; `IntoSystemConfigs<Marker>` with `SystemConfigTupleMarker`; `Condition`; `all_tuples!` from `bevy_utils` |
| 0.15.3 | input tag `(HasSystemInput, fn(In, P..) -> Out)`; `IntoSystem<In: SystemInput, ..>`; `validate_param` added |
| 0.16.1 | `all_tuples!` from `variadics_please`; `IntoScheduleConfigs<T, Marker>` with `ScheduleConfigTupleMarker` |
| 0.17.2 | `init_state(world)` and a separate `init_access`; `Condition` renamed `SystemCondition`; exclusive tag `(IsExclusiveFunctionSystem, Marker, Out)` |
| 0.18.1 | no change to these items |
| 0.19.1 | `validate_param` removed, `get_param` returns a `Result`; `Resource` becomes a subtrait of `Component` |
| 0.20.0 | `IsExclusiveFunctionSystem` removed; `&mut World` is a `SystemParam` |

Through all of it, the tag of a function system was a function-pointer type, the
double higher-ranked bound and `call_inner` stayed, the tuple impls were
generated by `all_tuples!`, and tuples of systems had a compositional tag. The
pattern is stable; the API wrapped around it is not. When you read Bevy's source
or its error messages, check the version.

## When a function is not a system

Finally, what does the compiler say when a function cannot be a system? Here is
one whose second argument is a plain `f32`
(`code/compile_fail/ch11_not_a_system.rs`):

```rust
fn wait(time: Res<Time>, seconds: f32) {
    let _ = (time.0, seconds);
}

pub fn caller(schedule: &mut Schedule) {
    schedule.add_systems(wait);
}
```

```text
error[E0277]: the trait bound `for<'a> fn(Res<'a, Time>, f32) {wait}: IntoScheduleConfigs<_>` is not satisfied
   --> compile_fail/ch11_not_a_system.rs:13:26
    |
 13 |     schedule.add_systems(wait);
    |              ----------- ^^^^ the trait `IntoSystem<(), (), _>` is not implemented for fn item `for<'a> fn(Res<'a, Time>, f32) {wait}`
    |              |
    |              required by a bound introduced by this call
    |
    = help: the following other types implement trait `IntoScheduleConfigs<Marker>`:
              `(S0,)` implements `IntoScheduleConfigs<(ScheduleConfigTupleMarker, P0)>`
              `(S0, S1)` implements `IntoScheduleConfigs<(ScheduleConfigTupleMarker, P0, P1)>`
              `(S0, S1, S2)` implements `IntoScheduleConfigs<(ScheduleConfigTupleMarker, P0, P1, P2)>`
              `(S0, S1, S2, S3)` implements `IntoScheduleConfigs<(ScheduleConfigTupleMarker, P0, P1, P2, P3)>`
              `(S0, S1, S2, S3, S4)` implements `IntoScheduleConfigs<(ScheduleConfigTupleMarker, P0, P1, P2, P3, P4)>`
              `(S0, S1, S2, S3, S4, S5)` implements `IntoScheduleConfigs<(ScheduleConfigTupleMarker, P0, P1, P2, P3, P4, P5)>`
              `(S0, S1, S2, S3, S4, S5, S6)` implements `IntoScheduleConfigs<(ScheduleConfigTupleMarker, P0, P1, P2, P3, P4, P5, P6)>`
              `(S0, S1, S2, S3, S4, S5, S6, S7)` implements `IntoScheduleConfigs<(ScheduleConfigTupleMarker, P0, P1, P2, P3, P4, P5, P6, P7)>`
            and 5 others
    = note: required for `for<'a> fn(Res<'a, Time>, f32) {wait}` to implement `IntoScheduleConfigs<_>`
note: required by a bound in `Schedule::add_systems`
   --> crates/mini-bevy/src/schedule.rs:112:23
    |
105 | impl Schedule {
...
110 |     pub fn add_systems<M>(
111 |         &mut self,
112 |         systems: impl IntoScheduleConfigs<M>,
    |                       ^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `Schedule::add_systems`
```

The error is reported at the outermost bound, the one on `add_systems` (the last
note shows it in `schedule.rs`, under the `impl Schedule` line of the block
that defines the method): `IntoScheduleConfigs<_>` is not satisfied, with the
tag still unknown (`_`). The
type is the higher-ranked function item type, `for<'a> fn(Res<'a, Time>, f32)
{wait}`. The label digs one level deeper: "the trait `IntoSystem<(), (), _>` is
not implemented". The compiler stops there. It does not say that the culprit is
`f32`, and the `on_unimplemented` message that `mini-bevy` attached to
`SystemParamFunction` ("is not a valid system") does not appear, because that
trait is not the one in the reported error: a custom message only applies when
its trait is the one that failed. The `help` lists the impls of the outer trait,
mostly tuples, which helps nobody here.

Bevy improves on this by putting `on_unimplemented` on `IntoSystem` as well
(bevy_ecs 0.20.1, `src/system/mod.rs`: "`{Self}` is not a valid system with input
`{In}` and output `{Out}`"), so its message names the function and says what kind
of system was expected. Even so, finding which argument is wrong is up to you.
Chapter 18 collects techniques for that: checking arguments one at a time, and
`#[diagnostic::on_unimplemented]` on the parameter trait itself.

## Common confusions

- **"The marker is a function pointer that Bevy calls."** No function pointer
  is ever created. `fn(P1, .., Pn) -> Out` is used as a type: a list of the
  parameter types that also serves as a tag.
- **"One of the two bounds is redundant."** Each fails alone, for different
  reasons: without the first the compiler cannot infer the parameter types
  (E0283); without the second, `run` cannot pass this run's items (E0308).
- **"`for<'a>` in the bound means the system lives for `'static`."** It means
  "for every lifetime": the function must accept items whatever lifetimes a run
  produces. It says nothing about how long the function lives.
- **"`call_inner` works around the two bounds."** Experiments point at the
  form of the bound, on `&'a mut Func`, rather than at the number of bounds;
  Exercise 3 lets you check.
- **"A tuple of systems is a system."** It is a configuration of several
  systems: `IntoScheduleConfigs` is implemented for tuples, `IntoSystem` is not.
  Use `pipe` to make one system out of two.
- **"Batches are what Bevy runs in parallel."** `mini-bevy` computes batches to
  show what *could* run together; Bevy's executor makes those decisions
  dynamically, from the same access information and the ordering constraints.

## Summary

- A function becomes a system through two layers of tags: the
  `SystemParamFunction` marker, a function-pointer type built from the parameter
  types and the output, and the `IntoSystem` tag that records which family of
  impls was used. Printing them shows the compiler's derivation.
- The double higher-ranked bound has two jobs: the bound on the parameter types
  lets inference find them; the bound on the items promises that the function
  accepts what a run will pass, for any lifetimes. Each half alone fails, with
  E0308 or E0283.
- `call_inner` exists because a direct call through `&mut Func` is rejected
  (E0618) when the bound is written on `&'a mut Func`.
- Inputs (`In<T>`) have their own impl, kept apart by the `HasSystemInput` tag;
  `pipe` joins systems whose output and input types match.
- `System` is the erased trait a schedule stores; `FunctionSystem` keeps the
  state and the accesses, with `PhantomData<fn() -> Marker>` for the tag.
- `IntoSystem` has three tagged families (function, exclusive, identity); Bevy
  0.20 removed the exclusive one by making `&mut World` a parameter.
- `IntoScheduleConfigs` passes a single system's tag through, uses `()` for
  converted configurations, and gives tuples the compositional tag
  `(ScheduleConfigTupleMarker, P0, .., Pn)`. Conditions are systems returning
  `bool`.
- A schedule computes, from types alone, which systems conflict and which could
  run together.

## Exercises

1. Predict the `IntoSystem` tags of `fn scaled(In(n): In<u32>, time: Res<Time>)
   -> u32` and of the closure `|mut s: ResMut<Score>| s.0 += 1`, then print them
   with a helper like `system_marker`.
   *Hint:* where does `HasSystemInput` go, and what is a closure's output type
   when its body is an assignment?
2. `mini-bevy` implements `SystemParamFunction` for up to twelve parameters.
   Write a system with thirteen `Local` parameters and read the error. Then make
   the same system work without changing the library.
   *Hint:* Chapter 10 showed that a tuple of parameters is a parameter.
3. In `code/compile_fail/ch11_direct_call.rs`, delete the first bound so that only
   `for<'a> &'a mut Func: FnMut(SystemParamItem<P0>, SystemParamItem<P1>)`
   remains. Does the direct call `self(p0, p1)` compile now? What does the answer
   say about the explanation in Bevy's comment?
   *Hint:* compare with `ch11_bound_on_func`, where the direct call works with
   two bounds.
4. Predict the batches of a schedule with these systems, in this order:
   `regenerate(Query<&mut Health>)`, `repair(Query<&mut Armor>)`,
   `harden(Query<(&Health, &mut Armor)>, Res<Difficulty>)`,
   `count(Query<&Health>, ResMut<Stats>)`,
   `tune(ResMut<Difficulty>, Res<Stats>)`. Then check.
   *Hint:* list each system's reads and writes; a system joins the last batch
   only if it is compatible with every member.
5. Write a run condition as an exclusive function, `below_cap(world: &mut World)
   -> bool`, that is true while a `Score` resource is below 3, and use it with
   `run_if` to stop a system that increments the score. Would Bevy 0.20 accept
   this condition?
   *Hint:* look at the bound on `SystemCondition`, and at which of `&World` and
   `&mut World` is a read-only parameter in bevy_ecs 0.20.1.
