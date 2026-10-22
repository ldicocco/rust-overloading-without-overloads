// harness: compile-fail E0308 extern=mini_bevy
//! Ablation 1: keep only the bound that mentions the parameter types `P0`,
//! `P1` themselves. Inference works, but `run` cannot pass what it has: items
//! with this run's lifetimes, not values of type `P0`, `P1`.
use mini_bevy::{SystemParam, SystemParamItem};

pub trait ParamFunction<Marker> {
    type Param: SystemParam;
    fn run(&mut self, param: SystemParamItem<'_, '_, Self::Param>);
}

// ANCHOR: impl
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
// ANCHOR_END: impl
