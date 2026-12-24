// harness: compile-fail E0119 extern=tupled
//! Two methods with the same name and the same argument types.
use tupled::overloads;

// ANCHOR: clauses
pub struct Shape(f64);

#[overloads]
impl Shape {
    pub fn scale(&mut self, k: f64) {
        self.0 *= k;
    }
    pub fn scale(&mut self, divisor: f64) {
        self.0 /= divisor;
    }
}
// ANCHOR_END: clauses
