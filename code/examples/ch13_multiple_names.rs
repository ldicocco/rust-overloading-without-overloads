// harness: run
//! With several names, `all_tuples!` passes groups: `(P0, p0), (P1, p1), ...`.
//! Here one name is used for types and the other for values.
//!
//! Run with: `cargo run --example ch13_multiple_names`

use overload_lab::all_tuples;

// ANCHOR: append
/// Add one element at the end of a tuple: `(1, 'a').append("b")` is
/// `(1, 'a', "b")`. The result type depends on the element: a generic
/// associated type.
trait Append {
    type Out<Item>;
    fn append<Item>(self, item: Item) -> Self::Out<Item>;
}

macro_rules! impl_append {
    ($(($P:ident, $p:ident)),*) => {
        impl<$($P),*> Append for ($($P,)*) {
            type Out<Item> = ($($P,)* Item,);
            fn append<Item>(self, item: Item) -> Self::Out<Item> {
                let ($($p,)*) = self;
                ($($p,)* item,)
            }
        }
    };
}

// impl_append!(); impl_append!((P0, p0)); impl_append!((P0, p0), (P1, p1)); ...
all_tuples!(impl_append, 0, 8, P, p);
// ANCHOR_END: append

fn main() {
    let t = ().append(1).append('a').append("b");
    println!("{t:?}");
    println!("{}", std::any::type_name_of_val(&t));
}
