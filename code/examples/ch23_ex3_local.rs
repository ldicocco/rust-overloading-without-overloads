// harness: run
//! Exercise 3: a boxed endpoint that stays on its thread.
//!
//! Run with: `cargo run --example ch23_ex3_local`

use std::rc::Rc;
use tupled::{Context, Endpoint, bind};

struct Ctx;
impl Context for Ctx {
    type Output = usize;
}

fn main() {
    // ANCHOR: solution
    let names = Rc::new(vec!["ada", "bob"]);
    let shared = Rc::clone(&names);
    let endpoint: Box<dyn Endpoint<Ctx>> = Box::new(bind(move || shared.len()));
    println!("{} of {:?}", endpoint.call(&mut Ctx), names);
    // ANCHOR_END: solution
}
