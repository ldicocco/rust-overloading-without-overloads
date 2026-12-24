// harness: compile-fail E0117 workspace=ecosystem extern=invoke,ecosystem_examples
//! A tuple that contains a local type is not a local type.
use ecosystem_examples::Area;
use invoke::Invoke;

// ANCHOR: foreign
pub struct Triangle;

impl Invoke<Area> for (Triangle, f64) {
    type Output = f64;
    fn invoke(self) -> f64 {
        self.1
    }
}
// ANCHOR_END: foreign
