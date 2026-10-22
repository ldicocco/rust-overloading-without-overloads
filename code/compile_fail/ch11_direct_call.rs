// harness: compile-fail E0618 extern=mini_bevy
//! Bevy's double bound, with the function called directly instead of through
//! a helper: the compiler does not treat `&mut Func` as callable here.
use mini_bevy::{SystemParam, SystemParamItem};

pub trait ParamFunction<Marker> {
    type Param: SystemParam;
    fn run(&mut self, param: SystemParamItem<'_, '_, Self::Param>);
}

// ANCHOR: impl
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
// ANCHOR_END: impl
