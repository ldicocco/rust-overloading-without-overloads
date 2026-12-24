// harness: compile-fail E0277 workspace=ecosystem extern=wasmtime
//! WebAssembly has no strings, so `String` cannot be a parameter.
use wasmtime::{Func, Store};

// ANCHOR: bad
pub fn caller(store: &mut Store<()>) -> Func {
    Func::wrap(store, |name: String| name.len() as u32)
}
// ANCHOR_END: bad
