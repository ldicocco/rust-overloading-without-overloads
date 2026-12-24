// harness: compile-fail E0277 extern=tupled
//! A `static` must be shareable between threads, and `dyn Endpoint` may not be.
use tupled::{Context, Endpoint, bind};

pub struct Ctx;
impl Context for Ctx {
    type Output = u8;
}

// ANCHOR: code
fn ready() -> u8 {
    1
}

pub static TABLE: [&dyn Endpoint<Ctx>; 1] = [&bind(ready)];
// ANCHOR_END: code
