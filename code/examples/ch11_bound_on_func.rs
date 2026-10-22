// harness: run
//! The same two bounds written on `Func` instead of `&'a mut Func`: inference
//! still works, and so does calling the function directly.
//!
//! Run with: `cargo run --example ch11_bound_on_func`

use mini_bevy::{Res, ResMut, SystemParam, SystemParamItem, World};

pub trait ParamFunction<Marker> {
    type Param: SystemParam;
    fn run(&mut self, param: SystemParamItem<'_, '_, Self::Param>);
}

// ANCHOR: impl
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
// ANCHOR_END: impl

struct Score(u32);
struct Time(f32);

fn award(mut score: ResMut<Score>, time: Res<Time>) {
    score.0 += (time.0 * 10.0) as u32;
}

fn run_once<M, F: ParamFunction<M>>(mut f: F, world: &mut World) {
    let mut state = <F::Param as SystemParam>::init_state(world);
    f.run(<F::Param as SystemParam>::get_param(&mut state, world));
}

fn main() {
    let mut world = World::new();
    world.insert_resource(Score(0));
    world.insert_resource(Time(1.5));
    run_once(award, &mut world);
    let mut calls = 0;
    run_once(
        move |_: Res<Time>, mut score: ResMut<Score>| {
            calls += 1;
            score.0 += calls;
        },
        &mut world,
    );
    println!("score = {}", world.resource::<Score>().0);
}
