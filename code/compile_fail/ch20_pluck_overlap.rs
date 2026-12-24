// harness: compile-fail E0119
//! Finding an element by type, without a tag: the head impl and the tail impl
//! overlap.

pub struct HCons<H, T>(pub H, pub T);
pub struct HNil;

// ANCHOR: impls
pub trait Pluck<Wanted> {
    type Rest;
    fn pluck(self) -> (Wanted, Self::Rest);
}

// The head is what we want.
impl<Wanted, Tail> Pluck<Wanted> for HCons<Wanted, Tail> {
    type Rest = Tail;
    fn pluck(self) -> (Wanted, Tail) {
        (self.0, self.1)
    }
}

// It is somewhere in the tail.
impl<Head, Tail: Pluck<Wanted>, Wanted> Pluck<Wanted> for HCons<Head, Tail> {
    type Rest = HCons<Head, Tail::Rest>;
    fn pluck(self) -> (Wanted, Self::Rest) {
        let (wanted, rest) = self.1.pluck();
        (wanted, HCons(self.0, rest))
    }
}
// ANCHOR_END: impls
