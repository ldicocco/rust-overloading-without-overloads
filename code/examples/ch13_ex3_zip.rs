// harness: run
//! Exercise 3: zip two tuples of the same arity, element by element, with four
//! names per element.
//!
//! Run with: `cargo run --example ch13_ex3_zip`

use overload_lab::all_tuples;

// ANCHOR: solution
trait Zip<Other> {
    type Out;
    fn zip(self, other: Other) -> Self::Out;
}

macro_rules! impl_zip {
    ($(($A:ident, $a:ident, $B:ident, $b:ident)),*) => {
        impl<$($A,)* $($B,)*> Zip<($($B,)*)> for ($($A,)*) {
            type Out = ($(($A, $B),)*);
            fn zip(self, other: ($($B,)*)) -> Self::Out {
                let ($($a,)*) = self;
                let ($($b,)*) = other;
                ($(($a, $b),)*)
            }
        }
    };
}

// impl_zip!((A0, a0, B0, b0), (A1, a1, B1, b1), ...)
all_tuples!(impl_zip, 0, 6, A, a, B, b);

fn main() {
    println!("{:?}", (1, 'x', "s").zip((2.0, true, [3])));
}
// ANCHOR_END: solution
