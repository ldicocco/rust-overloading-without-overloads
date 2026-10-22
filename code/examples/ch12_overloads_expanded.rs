// harness: run
//! What `#[overloads]` writes for the `Shape::scale` example, written by hand:
//! a hidden trait, one impl per clause, and one generic method.
//!
//! Run with: `cargo run --example ch12_overloads_expanded`

#[derive(Debug, Clone, PartialEq)]
struct Shape {
    w: f64,
    h: f64,
}

// ANCHOR: expansion
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __overload_Shape_scale<Args> {
    type Output;
    fn __call(&mut self, args: Args) -> Self::Output;
}

impl __overload_Shape_scale<(f64,)> for Shape {
    type Output = ();
    fn __call(&mut self, (k,): (f64,)) -> () {
        self.w *= k;
        self.h *= k;
    }
}

impl __overload_Shape_scale<(f64, f64)> for Shape {
    type Output = ();
    fn __call(&mut self, (kw, kh): (f64, f64)) -> () {
        self.w *= kw;
        self.h *= kh;
    }
}

impl Shape {
    fn scale<__Args>(
        &mut self,
        args: __Args,
    ) -> <Self as __overload_Shape_scale<__Args>>::Output
    where
        Self: __overload_Shape_scale<__Args>,
    {
        <Self as __overload_Shape_scale<__Args>>::__call(self, args)
    }
}
// ANCHOR_END: expansion

fn main() {
    let mut s = Shape { w: 1.0, h: 2.0 };
    s.scale((3.0,));
    s.scale((2.0, 0.5));
    println!("{s:?}");
}
