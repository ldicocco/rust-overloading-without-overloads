// harness: run
//! Exercise 2: add up the elements of a tuple of numbers of different types.
//!
//! Run with: `cargo run --example ch13_ex2_sum`

use overload_lab::all_tuples;

// ANCHOR: solution
trait SumF64 {
    fn sum_f64(self) -> f64;
}

macro_rules! impl_sum {
    ($($T:ident),*) => {
        #[allow(non_snake_case)]
        impl<$($T: Into<f64>),*> SumF64 for ($($T,)*) {
            fn sum_f64(self) -> f64 {
                let ($($T,)*) = self;
                0.0 $(+ $T.into())*
            }
        }
    };
}

all_tuples!(impl_sum, 0, 8, T);

fn main() {
    println!("{}", ().sum_f64());
    println!("{}", (1u8, 2.5f32, 3i32, 0.25f64).sum_f64());
}
// ANCHOR_END: solution
