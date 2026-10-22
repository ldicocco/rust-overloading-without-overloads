// harness: run
//! An overload set written by hand: a zero-sized type with one `Overload` impl
//! per signature. The impl to run is chosen from the tuple of argument types.
//!
//! Run with: `cargo run --example ch12_by_hand`

use overload_lab::Overload;

// ANCHOR: shapes
#[derive(Debug)]
struct Circle {
    r: f64,
}

#[derive(Debug)]
struct Rect {
    w: f64,
    h: f64,
}
// ANCHOR_END: shapes

// ANCHOR: set
/// The overload set. It holds no data: it is a name with impls.
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
struct area;

impl Overload<(Circle,)> for area {
    type Output = f64;
    fn call(&self, (c,): (Circle,)) -> f64 {
        std::f64::consts::PI * c.r * c.r
    }
}

impl Overload<(Rect,)> for area {
    type Output = f64;
    fn call(&self, (r,): (Rect,)) -> f64 {
        r.w * r.h
    }
}

impl Overload<(f64, f64)> for area {
    type Output = f64;
    fn call(&self, (w, h): (f64, f64)) -> f64 {
        w * h
    }
}
// ANCHOR_END: set

fn main() {
    // ANCHOR: calls
    println!("{:.3}", area.call((Circle { r: 1.0 },)));
    println!("{:.3}", area.call((Rect { w: 2.0, h: 3.0 },)));
    println!("{:.3}", area.call((2.0, 5.0)));
    // ANCHOR_END: calls

    // ANCHOR: zero_sized
    println!("size of `area`: {} bytes", std::mem::size_of_val(&area));
    println!("type of `area`: {}", std::any::type_name::<area>());
    // ANCHOR_END: zero_sized
}
