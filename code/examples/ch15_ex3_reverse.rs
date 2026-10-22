// harness: run
//! Exercise 15.3: reversing a heterogeneous list, at the type level and at run
//! time, with an accumulator.
//!
//! Run with: `cargo run --example ch15_ex3_reverse`

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HNil;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HCons<H, T>(pub H, pub T);

macro_rules! hlist {
    () => { HNil };
    ($head:expr $(, $rest:expr)* $(,)?) => { HCons($head, hlist!($($rest),*)) };
}

// ANCHOR: solution
/// Move the elements of `Self`, one by one, onto the front of `Acc`.
pub trait ReverseOnto<Acc> {
    type Output;
    fn reverse_onto(self, acc: Acc) -> Self::Output;
}

/// Nothing left to move: the accumulator is the answer.
impl<Acc> ReverseOnto<Acc> for HNil {
    type Output = Acc;
    fn reverse_onto(self, acc: Acc) -> Acc {
        acc
    }
}

/// Move the head onto the accumulator, then continue with the tail.
impl<H, T, Acc> ReverseOnto<Acc> for HCons<H, T>
where
    T: ReverseOnto<HCons<H, Acc>>,
{
    type Output = T::Output;
    fn reverse_onto(self, acc: Acc) -> Self::Output {
        self.1.reverse_onto(HCons(self.0, acc))
    }
}

/// Reversing is moving everything onto the empty list.
pub fn reverse<L: ReverseOnto<HNil>>(list: L) -> L::Output {
    list.reverse_onto(HNil)
}
// ANCHOR_END: solution

fn main() {
    let reversed = reverse(hlist![1, "two", 3.0]);
    println!("{reversed:?}");
    println!(
        "{}",
        std::any::type_name_of_val(&reversed).replace("ch15_ex3_reverse::", "")
    );
    assert_eq!(reverse(HNil), HNil);
}
