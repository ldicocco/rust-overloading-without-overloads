// harness: compile-fail E0283 extern=mini_bevy
//! Ablation 2: keep only the bound that mentions the items. The impl compiles,
//! but no call can use it: the parameter types cannot be recovered from the
//! items, because many parameter types could have the same item type.
use mini_bevy::{Res, ResMut, SystemParam, SystemParamItem};

pub trait ParamFunction<Marker> {
    type Param: SystemParam;
    fn run(&mut self, param: SystemParamItem<'_, '_, Self::Param>);
}

// ANCHOR: impl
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
// ANCHOR_END: impl

// ANCHOR: caller
pub fn takes<M, F: ParamFunction<M>>(_f: F) {}

pub struct Score(pub u32);
pub struct Time(pub f32);
fn award(_score: ResMut<Score>, _time: Res<Time>) {}

pub fn caller() {
    takes(award);
}
// ANCHOR_END: caller
