// harness: run
//! Exercise 3: `is_copy!(value)` with two tiers.
//!
//! Run with: `cargo run --example ch04_ex3_is_copy`

// ANCHOR: solution
pub struct Probe<'a, T>(pub &'a T);

pub trait IsCopy {
    fn is_copy(&self) -> bool {
        true
    }
}
impl<T: Copy> IsCopy for &Probe<'_, T> {}

pub trait NotCopy {
    fn is_copy(&self) -> bool {
        false
    }
}
impl<T> NotCopy for Probe<'_, T> {}

macro_rules! is_copy {
    ($value:expr) => {{
        #[allow(unused_imports)]
        use $crate::{IsCopy as _, NotCopy as _};
        (&&$crate::Probe(&$value)).is_copy()
    }};
}
// ANCHOR_END: solution

fn main() {
    println!("i32:        {}", is_copy!(5));
    println!("&str:       {}", is_copy!("text"));
    println!("String:     {}", is_copy!(String::from("text")));
    println!("(u8, char): {}", is_copy!((1u8, 'c')));
    println!("Vec<u8>:    {}", is_copy!(vec![1u8]));
}
