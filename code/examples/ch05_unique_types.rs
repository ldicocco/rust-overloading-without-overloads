// harness: run
//! Every function item and every closure has its own type, and that type is
//! zero-sized unless the closure captures something.
//!
//! Run with: `cargo run --example ch05_unique_types`

use std::any::{TypeId, type_name_of_val};
use std::mem::size_of_val;

// ANCHOR: items
fn double(x: i32) -> i32 {
    x * 2
}

fn triple(x: i32) -> i32 {
    x * 3
}
// ANCHOR_END: items

/// The `TypeId` of a value's type (types without lifetimes only).
fn type_id_of<T: 'static>(_: &T) -> TypeId {
    TypeId::of::<T>()
}

fn main() {
    // ANCHOR: values
    let f = double;
    let g = triple;
    let c1 = |x: i32| x * 2;
    let c2 = |x: i32| x * 2;
    let factor = 5_i64;
    let c3 = move |x: i32| i64::from(x) * factor;
    // ANCHOR_END: values

    // ANCHOR: report
    for (name, type_name, size) in [
        ("f", type_name_of_val(&f), size_of_val(&f)),
        ("g", type_name_of_val(&g), size_of_val(&g)),
        ("c1", type_name_of_val(&c1), size_of_val(&c1)),
        ("c2", type_name_of_val(&c2), size_of_val(&c2)),
        ("c3", type_name_of_val(&c3), size_of_val(&c3)),
    ] {
        println!("{name:<3} {size} bytes  {type_name}");
    }
    println!(
        "f and g have the same type:   {}",
        type_id_of(&f) == type_id_of(&g)
    );
    println!(
        "c1 and c2 have the same type: {}",
        type_id_of(&c1) == type_id_of(&c2)
    );
    // ANCHOR_END: report

    assert_eq!(f(2) + g(2) + c1(1) + c2(1), 14);
    assert_eq!(c3(2), 10);
}
