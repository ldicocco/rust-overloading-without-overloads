// harness: run
//! The double bound of `SystemParamFunction`, in a trait of our own: with both
//! halves, the compiler infers the parameter types from a plain function and
//! `run` can call it with this run's items.
//!
//! Run with: `cargo run --example ch11_double_bound`

use mini_bevy::{Res, ResMut, SystemParam, SystemParamItem, World, short_type_name};

// ANCHOR: trait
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
// ANCHOR_END: trait

struct Score(u32);
struct Time(f32);

fn award(mut score: ResMut<Score>, time: Res<Time>) {
    score.0 += (time.0 * 10.0) as u32;
}

// ANCHOR: run
/// What the compiler inferred for `Param`, and one run by hand.
fn run_once<M, F: ParamFunction<M>>(mut f: F, world: &mut World) {
    println!("Param = {}", short_type_name::<F::Param>());
    let mut state = <F::Param as SystemParam>::init_state(world);
    let items = <F::Param as SystemParam>::get_param(&mut state, world);
    f.run(items);
}
// ANCHOR_END: run

fn main() {
    let mut world = World::new();
    world.insert_resource(Score(0));
    world.insert_resource(Time(1.5));

    // ANCHOR: calls
    run_once(award, &mut world);
    run_once(
        |time: Res<Time>, mut score: ResMut<Score>| score.0 += time.0 as u32,
        &mut world,
    );
    println!("score = {}", world.resource::<Score>().0);
    // ANCHOR_END: calls
}
