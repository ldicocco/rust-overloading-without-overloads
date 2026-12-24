//! What the programs of Part VI share. The programs themselves are in
//! `examples/`: each of them is a crate of its own, which is what makes this
//! library "another crate" for the examples about open overload sets.

use invoke::{Invoke, invoke};

// ANCHOR: open_set
/// The name of the overload set: a tag, not a set of impls.
pub struct Area;

/// `area(args)`: the overload is chosen by the type of `args`.
pub fn area<Args: Invoke<Area>>(args: Args) -> Args::Output {
    invoke(Area, args)
}

impl Invoke<Area> for f64 {
    type Output = f64;
    fn invoke(self) -> f64 {
        self * self
    }
}

impl Invoke<Area> for (f64, f64) {
    type Output = f64;
    fn invoke(self) -> f64 {
        self.0 * self.1
    }
}
// ANCHOR_END: open_set
