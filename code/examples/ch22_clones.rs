// harness: run
//! What `FnOnce + Clone` costs, and what `Fn` does not: how often a handler's
//! captured data is cloned.
//!
//! Run with: `cargo run --example ch22_clones`

use std::cell::Cell;

use overload_lab::extractor_framework;
use tupled::{Endpoint, bind};

pub struct Ctx;

extractor_framework! {
    context = Ctx; output = String; extractor = FromCtx; handler = CtxHandler;
}

impl tupled::Context for Ctx {
    type Output = String;
}

// ANCHOR: clones
thread_local!(static CLONES: Cell<u32> = const { Cell::new(0) });

/// Something that a handler captures, and that counts its clones.
struct Settings(&'static str);

impl Clone for Settings {
    fn clone(&self) -> Self {
        CLONES.set(CLONES.get() + 1);
        Settings(self.0)
    }
}

fn main() {
    let settings = Settings("verbose");
    let handler = move || {
        let Settings(mode) = &settings;
        mode.to_string()
    };

    let lab = handler.clone().into_boxed();
    CLONES.set(0);
    for _ in 0..3 {
        lab(&mut Ctx);
    }
    println!("Chapter 14, three calls: {} clones", CLONES.get());

    let endpoint = bind(handler);
    CLONES.set(0);
    for _ in 0..3 {
        endpoint.call(&mut Ctx);
    }
    println!("tupled, three calls:     {} clones", CLONES.get());
}
// ANCHOR_END: clones
