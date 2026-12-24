// harness: run
//! Chapter 19, Exercise 3: constructors and methods with named arguments.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_ex3_bon_methods`

use bon::bon;

// ANCHOR: solution
#[derive(Debug)]
struct Rect {
    w: f64,
    h: f64,
}

#[bon]
impl Rect {
    #[builder]
    fn new(w: f64, h: Option<f64>) -> Self {
        Rect {
            w,
            h: h.unwrap_or(w),
        } // a square unless told otherwise
    }

    #[builder]
    fn scale(
        &mut self,
        #[builder(default = 1.0)] x: f64,
        #[builder(default = 1.0)] y: f64,
    ) {
        self.w *= x;
        self.h *= y;
    }
}
// ANCHOR_END: solution

fn main() {
    let mut rect = Rect::builder().w(2.0).build();
    println!("{rect:?}");
    rect.scale().y(3.0).call();
    println!("{rect:?}");
}
