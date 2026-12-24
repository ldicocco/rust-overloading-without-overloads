// harness: run
//! `Func::wrap` (wasmtime 52.0.1) reads a WebAssembly signature off a closure,
//! and `typed` checks it again when the types come back.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_wasmtime`

use wasmtime::{Caller, Engine, Func, Store};

fn main() -> wasmtime::Result<()> {
    // ANCHOR: wrap
    let engine = Engine::default();
    let mut store = Store::new(&engine, 0_u32); // the store's data: a call counter

    let add = Func::wrap(&mut store, |a: i32, b: i32| a + b);
    let scale = Func::wrap(&mut store, |x: f64, k: u32| x * f64::from(k));
    let count = Func::wrap(&mut store, |mut caller: Caller<'_, u32>, by: u32| {
        *caller.data_mut() += by;
        *caller.data()
    });
    println!("add:   {}", add.ty(&store));
    println!("scale: {}", scale.ty(&store));
    println!("count: {}", count.ty(&store));
    // ANCHOR_END: wrap

    // ANCHOR: typed
    // `add` is a plain `Func` now: its Rust types are gone. `typed` asks for them
    // back, and compares them with the signature that was stored.
    let typed_add = add.typed::<(i32, i32), i32>(&store)?;
    println!("2 + 3 = {}", typed_add.call(&mut store, (2, 3))?);

    let typed_count = count.typed::<u32, u32>(&store)?;
    typed_count.call(&mut store, 2)?;
    println!("count = {}", typed_count.call(&mut store, 5)?);

    if let Err(error) = add.typed::<(i32, f32), i32>(&store) {
        println!("refused: {error:#}");
    }
    // ANCHOR_END: typed
    Ok(())
}
