// harness: run
//! Finding an element of a heterogeneous list by its type, written by hand: a tag
//! keeps the two impls apart, and the compiler infers it.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_pluck_by_hand`

use mini_bevy::short_type_name;
use std::marker::PhantomData;

#[derive(Debug)]
struct HCons<H, T>(H, T);
#[derive(Debug)]
struct HNil;

// ANCHOR: tags
/// Tags. No value of these types ever exists.
struct Here;
struct There<I>(PhantomData<I>);

trait Pluck<Wanted, Index> {
    type Rest;
    fn pluck(self) -> (Wanted, Self::Rest);
}
// ANCHOR_END: tags

// ANCHOR: impls
impl<Wanted, Tail> Pluck<Wanted, Here> for HCons<Wanted, Tail> {
    type Rest = Tail;
    fn pluck(self) -> (Wanted, Tail) {
        (self.0, self.1)
    }
}

impl<Head, Tail, Wanted, I> Pluck<Wanted, There<I>> for HCons<Head, Tail>
where
    Tail: Pluck<Wanted, I>,
{
    type Rest = HCons<Head, Tail::Rest>;
    fn pluck(self) -> (Wanted, Self::Rest) {
        let (wanted, rest) = self.1.pluck();
        (wanted, HCons(self.0, rest)) // put the head back
    }
}
// ANCHOR_END: impls

// ANCHOR: calls
fn index_of<Wanted, I, L: Pluck<Wanted, I>>(_: &L) -> String {
    short_type_name::<I>()
}

fn main() {
    let list = HCons(7_u8, HCons("seven", HCons(7.0_f64, HNil)));
    println!("u8   {}", index_of::<u8, _, _>(&list));
    println!("&str {}", index_of::<&str, _, _>(&list));
    println!("f64  {}", index_of::<f64, _, _>(&list));

    let (text, rest): (&str, _) = list.pluck();
    println!("took {text:?}, left {rest:?}");
}
// ANCHOR_END: calls
